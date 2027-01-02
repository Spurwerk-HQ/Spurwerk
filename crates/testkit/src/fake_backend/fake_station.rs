// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The command station as someone standing next to it sees it.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::Weak;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Detection;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::Functions;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Presence;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TurnoutPosition;
use spwk_shared_kernel::api::Timestamp;

use crate::fake_backend::Answers;
use crate::fake_backend::PeerFrame;
use crate::fake_backend::QueueFlow;
use crate::fake_backend::post::Post;
use crate::fake_backend::station::Station;

/// How long the sinks may take for what the command station said.
const SETTLE_LIMIT: Duration = Duration::from_secs(10);

/// How often a stalled writer looks whether it can go on.
const STALL_POLL: Duration = Duration::from_micros(200);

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
            state: Arc::new(Mutex::new(Station::new(track_power))),
        }
    }

    /// Sets which watchdog over the connection it offers to the backends that connect to it.
    #[must_use]
    pub fn with_watchdog(self, offer: ConnectionWatchdog) -> Self {
        self.lock().watchdog.offer = offer;
        self
    }

    /// Lets every frame that has begun reach it, also one that its writer has to give up: a mistake
    /// of the backend, or a frame that was too far on.
    #[must_use]
    pub fn with_void_frames(self) -> Self {
        self.lock().takes_void_frames = true;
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

    /// Whether the writer of the queue stands still in the middle of a frame.
    #[must_use]
    pub fn is_frame_stalled(&self) -> bool {
        self.lock().is_frame_stalled
    }

    /// Switches the track power at the command station itself.
    pub fn switch_by_hand(&self, power: TrackPower) {
        let mut station = self.lock();
        station.power(power);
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
        self.lock().hold_own_stop();
    }

    /// Cuts the connection; the backend notices it at once. The layout goes on as it is.
    pub fn cut(&self) {
        self.lock().cut();
    }

    /// Restores the connection.
    pub fn restore(&self) {
        self.lock().plug_in();
    }

    /// Waits until the program has heard everything that the command station said.
    ///
    /// # Panics
    ///
    /// Panics when a sink does not return.
    pub fn settle(&self) {
        let end = Instant::now() + SETTLE_LIMIT;
        let mut station = self.lock();
        station.poll();
        while !station.is_heard() {
            station.wake_couriers();
            drop(station);
            assert!(Instant::now() < end, "a sink does not return");
            thread::yield_now();
            station = self.lock();
        }
    }

    /// The power that its track has.
    #[must_use]
    pub fn track_power(&self) -> TrackPower {
        self.lock().track_power
    }

    /// When the power of its track last changed, by the clock of the backend, or `None` while it has
    /// not.
    #[must_use]
    pub fn power_changed_at(&self) -> Option<Timestamp> {
        self.lock().power_changed_at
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

    /// When it took in the stop of every locomotive, each time by the clock of the backend.
    #[must_use]
    pub fn stops(&self) -> Vec<Timestamp> {
        self.lock().stops.clone()
    }

    /// When it last answered the backend, by the clock of the backend.
    #[must_use]
    pub fn answered_at(&self) -> Timestamp {
        self.lock().answered_at()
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

    /// Whether the queue in front of it lets a command through.
    pub(super) fn is_ready(&self) -> bool {
        self.lock().is_ready()
    }

    /// Lets the writer of a frame wait as long as the queue is stalled, while nobody holds the
    /// command station.
    pub(super) fn await_flow(&self) {
        while self.lock().stall_frame() {
            thread::sleep(STALL_POLL);
        }
    }

    /// Takes what waits with `take` and hands it over one after another, while nobody holds the
    /// command station. `under_way` names the connection.
    pub(super) fn deliver<T>(
        &self,
        under_way: &Arc<AtomicUsize>,
        take: fn(&mut Post) -> Vec<T>,
        hand_over: impl Fn(T),
    ) {
        let mut station = self.lock();
        if !station.is_present(under_way) {
            return;
        }
        let items = take(&mut station.post);
        under_way.fetch_add(1, Ordering::SeqCst);
        drop(station);
        items.into_iter().for_each(hand_over);
        under_way.fetch_sub(1, Ordering::SeqCst);
    }

    pub(super) fn downgrade(&self) -> WeakStation {
        WeakStation(Arc::downgrade(&self.state))
    }

    #[expect(
        clippy::expect_used,
        reason = "a command station that broke has to fail the test"
    )]
    pub(super) fn lock(&self) -> MutexGuard<'_, Station> {
        let mut station = self.state.lock().expect("no thread panics with it");
        station.catch_up();
        station
    }
}

/// Reaches a command station that someone else keeps.
#[derive(Clone, Debug)]
pub(super) struct WeakStation(Weak<Mutex<Station>>);

impl WeakStation {
    pub(super) fn upgrade(&self) -> Option<FakeStation> {
        let state = self.0.upgrade()?;
        Some(FakeStation { state })
    }
}
