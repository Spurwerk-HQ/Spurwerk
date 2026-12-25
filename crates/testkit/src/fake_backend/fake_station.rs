// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The command station as someone standing next to it sees it.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessorySupport;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Detection;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::Functions;
use spwk_hal::api::LinkState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Presence;
use spwk_hal::api::Report;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::TurnoutPosition;
use spwk_hal::api::WatchdogState;
use spwk_shared_kernel::api::Timestamp;

use crate::fake_backend::Answers;
use crate::fake_backend::PeerFrame;
use crate::fake_backend::QueueFlow;
use crate::fake_backend::Station;
use crate::fake_backend::Watchdog;
use crate::fake_backend::fake_locomotives::Locomotives;
use crate::fake_backend::fake_track::Track;

/// The command station behind a [`FakeBackend`], as someone standing next to it sees it; its
/// clones are the same one.
///
/// [`FakeBackend`]: crate::fake_backend::FakeBackend
#[derive(Clone, Debug)]
pub struct FakeStation {
    state: Arc<Mutex<Station>>,
}

impl FakeStation {
    /// A command station whose track power is `track_power`.
    #[must_use]
    pub fn new(track_power: TrackPower) -> Self {
        Self {
            state: Arc::new(Mutex::new(Station {
                track_power,
                answers: Answers::default(),
                queue: QueueFlow::default(),
                frames: Vec::new(),
                taken_at: None,
                stops: Vec::new(),
                watchdog: Watchdog {
                    offer: ConnectionWatchdog::default(),
                    state: WatchdogState::Off,
                    heard_at: Timestamp::default(),
                },
                locomotives: Locomotives::default(),
                track: Track::default(),
                link: LinkState::Up,
                ways: None,
            })),
        }
    }

    /// Sets which watchdog over the connection it offers to the backends that connect to it.
    #[must_use]
    pub fn with_watchdog(self, offer: ConnectionWatchdog) -> Self {
        self.lock().watchdog.offer = offer;
        self
    }

    /// Sets what it offers for driving to the backends that connect to it.
    #[must_use]
    pub fn with_driving(self, support: DrivingSupport) -> Self {
        self.lock().locomotives.support = support;
        self
    }

    /// Lets it switch accessories for the backends that connect to it.
    #[must_use]
    pub fn with_accessories(self) -> Self {
        self.lock().track.accessories = AccessorySupport::ByAddress;
        self
    }

    /// Sets which detectors it has.
    #[must_use]
    pub fn with_feedback(self, support: FeedbackSupport) -> Self {
        self.lock().track.feedback = support;
        self
    }

    /// Sets whether it answers from now on.
    pub fn set_answers(&self, answers: Answers) {
        self.lock().answers = answers;
    }

    /// Sets whether the queue in front of it moves; what waits goes out with the next command.
    pub fn set_queue(&self, queue: QueueFlow) {
        self.lock().queue = queue;
    }

    /// Switches the track power at the command station itself.
    pub fn switch_by_hand(&self, power: TrackPower) {
        let mut station = self.lock();
        station.track_power = power;
        station.report_power();
    }

    /// Drives a locomotive with a throttle that is plugged into the command station.
    pub fn drive_by_hand(&self, address: LocomotiveAddress, motion: Motion) {
        let mut station = self.lock();
        station.locomotives.at(address).motion = motion;
        station.report_locomotive(address);
    }

    /// Switches functions of a locomotive with a throttle that is plugged into the command station.
    pub fn switch_functions_by_hand(&self, address: LocomotiveAddress, functions: Functions) {
        let mut station = self.lock();
        let locomotive = station.locomotives.at(address);
        locomotive.functions = locomotive.functions.updated(functions);
        station.report_locomotive(address);
    }

    /// Sets an accessory at the command station itself.
    pub fn set_accessory_by_hand(&self, address: AccessoryAddress, position: TurnoutPosition) {
        let mut station = self.lock();
        let heard = station.track.set(address, position);
        station.report_all(heard);
    }

    /// Lets the detector at `input` tell this.
    pub fn occupy(&self, input: FeedbackInput, occupancy: Occupancy) {
        let mut station = self.lock();
        let heard = station.track.occupy(input, occupancy);
        station.report(heard);
    }

    /// Lets a locomotive answer through RailCom, or fall silent.
    pub fn detect(&self, detection: Detection, presence: Presence) {
        let mut station = self.lock();
        let heard = station.track.detect(detection, presence);
        station.report(heard);
    }

    /// Presses the stop key at the command station itself.
    pub fn press_stop_key(&self) {
        let mut station = self.lock();
        station.locomotives.stop();
        station.track_power = TrackPower::Off;
        station.raise(AlarmKind::StopHeld);
        station.report(Report::Stopped);
    }

    /// Cuts the connection; the backend notices it at once. The layout goes on as it is.
    pub fn cut(&self) {
        let mut station = self.lock();
        let is_known = station
            .ways
            .as_ref()
            .is_some_and(|ways| ways.support != TrackPowerSupport::None);
        let track_power = is_known.then_some(station.track_power);
        station.raise(AlarmKind::ConnectionLost { track_power });
        station.report(Report::Link(LinkState::Lost));
        station.link = LinkState::Lost;
    }

    /// Restores the connection.
    pub fn restore(&self) {
        let mut station = self.lock();
        station.link = LinkState::Up;
        station.raise(AlarmKind::ConnectionReturned);
        station.report(Report::Link(LinkState::Up));
    }

    /// The power that its track has.
    #[must_use]
    pub fn track_power(&self) -> TrackPower {
        self.lock().track_power
    }

    /// How the locomotive at `address` moves.
    #[must_use]
    pub fn motion(&self, address: LocomotiveAddress) -> Motion {
        self.lock().locomotives.at(address).motion
    }

    /// The functions of the locomotive at `address`.
    #[must_use]
    pub fn functions(&self, address: LocomotiveAddress) -> Functions {
        self.lock().locomotives.at(address).functions
    }

    /// How the accessory at `address` is set, or `None` while nobody has set it.
    #[must_use]
    pub fn position(&self, address: AccessoryAddress) -> Option<TurnoutPosition> {
        self.lock().track.position(address)
    }

    /// Everything that reached it, in its order.
    #[must_use]
    pub fn frames(&self) -> Vec<PeerFrame> {
        self.lock().frames.clone()
    }

    /// When the stop of every locomotive arrived, each time by the clock of the backend.
    #[must_use]
    pub fn stops(&self) -> Vec<Timestamp> {
        self.lock().stops.clone()
    }

    /// Every command that reached it, in their order.
    #[must_use]
    pub fn received(&self) -> Vec<Command> {
        let command = |frame: &PeerFrame| match frame {
            PeerFrame::Command(command) => Some(*command),
            PeerFrame::StopLocomotives | PeerFrame::StopTrackPower | PeerFrame::Heartbeat => None,
        };
        self.lock().frames.iter().filter_map(command).collect()
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, Station> {
        let mut station = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        station.watch();
        station
    }
}
