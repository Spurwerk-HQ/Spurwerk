// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a command station in memory is and does.
//!
//! Nothing here calls a sink: whatever the program has to learn waits for the
//! [couriers](crate::fake_backend::courier), so that nobody holds the station meanwhile.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;
use std::thread::Thread;

use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::Command;
use spwk_hal::api::CommandNumber;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Event;
use spwk_hal::api::FrameGate;
use spwk_hal::api::FrameMark;
use spwk_hal::api::HEARTBEAT_LIMIT;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::MessageDirection;
use spwk_hal::api::Report;
use spwk_hal::api::SpeedStep;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::WatchdogState;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::TimeSlot;
use spwk_shared_kernel::api::Timestamp;

use crate::fake_backend::Answers;
use crate::fake_backend::PeerFrame;
use crate::fake_backend::QueueFlow;
use crate::fake_backend::fake_lane::ConfirmedStop;
use crate::fake_backend::fake_lane::LaneFrame;
use crate::fake_backend::fake_locomotives::Locomotives;
use crate::fake_backend::fake_track::Track;
use crate::fake_backend::post::News;
use crate::fake_backend::post::Post;
use crate::fake_backend::station::link::Cable;
use crate::fake_backend::station::link::Link;

mod link;

#[derive(Debug)]
pub(super) struct Station {
    pub(super) track_power: TrackPower,
    /// When that last changed.
    pub(super) power_changed_at: Option<Timestamp>,
    /// The track power that the backend heard of last, or `None` while it does not know it.
    reported_power: Option<TrackPower>,
    pub(super) answers: Answers,
    pub(super) queue: QueueFlow,
    /// Whether the writer of the queue stands still in the middle of a frame.
    pub(super) is_frame_stalled: bool,
    /// Whether a frame that has begun reaches it whatever happens meanwhile.
    pub(super) takes_void_frames: bool,
    pub(super) frames: Vec<PeerFrame>,
    /// The last command that has reached it or never will.
    covered: CommandNumber,
    /// When the last command went out.
    taken_at: Option<Timestamp>,
    /// When the stop of every locomotive arrived.
    pub(super) stops: Vec<Timestamp>,
    pub(super) watchdog: Watchdog,
    pub(super) locomotives: Locomotives,
    pub(super) track: Track,
    cable: Cable,
    link: Link,
    pub(super) ways: Option<Ways>,
    pub(super) post: Post,
}

/// The watchdog over the connection.
#[derive(Clone, Copy, Debug)]
pub(super) struct Watchdog {
    pub(super) offer: ConnectionWatchdog,
    state: WatchdogState,
    heard_at: Timestamp,
}

/// The connection to the program.
#[derive(Debug)]
pub(super) struct Ways {
    pub(super) support: TrackPowerSupport,
    pub(super) clock: Arc<dyn Clock>,
    pub(super) gate: Arc<FrameGate>,
    /// What the priority lane writes.
    pub(super) lane: Receiver<LaneFrame>,
    /// What the priority lane learns of it.
    pub(super) confirmed: Arc<ConfirmedStop>,
    /// When the command station last answered.
    pub(super) heard_at: Arc<TimeSlot>,
    /// The couriers and the thread of the command station.
    pub(super) threads: Vec<Thread>,
    /// How many couriers are on their way. It lives as long as this connection.
    pub(super) under_way: Arc<AtomicUsize>,
}

impl Station {
    pub(super) fn new(track_power: TrackPower) -> Self {
        Self {
            track_power,
            power_changed_at: None,
            reported_power: None,
            answers: Answers::default(),
            queue: QueueFlow::default(),
            is_frame_stalled: false,
            takes_void_frames: false,
            frames: Vec::new(),
            covered: CommandNumber::default(),
            taken_at: None,
            stops: Vec::new(),
            watchdog: Watchdog {
                offer: ConnectionWatchdog::default(),
                state: WatchdogState::Off,
                heard_at: Timestamp::default(),
            },
            locomotives: Locomotives::default(),
            track: Track::default(),
            cable: Cable::Plugged,
            link: Link::Up,
            ways: None,
            post: Post::default(),
        }
    }

    /// Begins a connection, about which nothing is known yet.
    pub(super) fn connect(&mut self, ways: Ways) {
        self.post = Post::default();
        self.reported_power = None;
        self.covered = CommandNumber::default();
        self.ways = Some(ways);
    }

    /// Takes in what the priority lane has written and stops the layout when the heartbeats have
    /// ended.
    pub(super) fn catch_up(&mut self) {
        while self.link != Link::Returning
            && let Some(frame) = self
                .ways
                .as_ref()
                .and_then(|ways| ways.lane.try_recv().ok())
        {
            self.take_lane_frame(frame);
        }
        self.watch();
    }

    fn take_lane_frame(&mut self, frame: LaneFrame) {
        if self.cable == Cable::Cut {
            return;
        }
        match frame {
            LaneFrame::Stop { hold, covers } => self.stop(hold, covers),
            LaneFrame::Heartbeat => {
                // One that comes too late does not hide the silence before it.
                self.watch();
                self.frames.push(PeerFrame::Heartbeat);
                self.watchdog.heard_at = self.now().unwrap_or_default();
            }
        }
    }

    fn watch(&mut self) {
        let Watchdog {
            offer,
            state,
            heard_at,
        } = self.watchdog;
        let is_waiting = offer == ConnectionWatchdog::WithHeartbeat && state == WatchdogState::On;
        let silence = |ways: &Ways| ways.clock.now().since(heard_at);
        let is_silent = self.ways.as_ref().map(silence) >= Some(HEARTBEAT_LIMIT);
        if is_waiting && is_silent {
            self.power(TrackPower::Off);
        }
    }

    /// Gives the track this power, whoever asked for it.
    pub(super) fn power(&mut self, power: TrackPower) {
        if self.track_power != power {
            self.track_power = power;
            self.power_changed_at = self.now();
        }
    }

    /// Whether the program has heard everything that it said.
    pub(super) fn is_heard(&self) -> bool {
        let is_under_way = |ways: &Ways| ways.under_way.load(Ordering::SeqCst) > 0;
        self.link != Link::Returning
            && self.post.is_empty()
            && !self.ways.as_ref().is_some_and(is_under_way)
    }

    /// Whether `under_way` belongs to the present connection.
    pub(super) fn is_present(&self, under_way: &Arc<AtomicUsize>) -> bool {
        let is_same = |ways: &Ways| Arc::ptr_eq(&ways.under_way, under_way);
        self.ways.as_ref().is_some_and(is_same)
    }

    fn now(&self) -> Option<Timestamp> {
        self.ways.as_ref().map(|ways| ways.clock.now())
    }

    /// Whether the queue in front of it lets a command through.
    pub(super) fn is_ready(&self) -> bool {
        match self.queue {
            QueueFlow::Free | QueueFlow::Stalled => true,
            QueueFlow::Blocked => false,
            QueueFlow::OnePer(pause) => match (self.now(), self.taken_at) {
                (Some(now), Some(taken_at)) => now.since(taken_at) >= pause,
                _ => true,
            },
        }
    }

    /// Notes whether the writer has to stand still in the middle of its frame, and returns it.
    pub(super) fn stall_frame(&mut self) -> bool {
        self.is_frame_stalled = self.queue == QueueFlow::Stalled;
        self.is_frame_stalled
    }

    /// Takes the frame of `command` in, unless its writer has to give it up.
    pub(super) fn end_frame(
        &mut self,
        frame: &FrameMark<'_>,
        number: CommandNumber,
        command: Command,
    ) {
        self.covered = self.covered.max(number);
        if frame.is_wanted() || self.takes_void_frames {
            self.take(command);
        }
    }

    fn take(&mut self, command: Command) {
        self.expire();
        if self.link != Link::Up || self.cable == Cable::Cut {
            return;
        }
        self.taken_at = self.now();
        self.frames.push(PeerFrame::Command(command));
        self.note(MessageDirection::Sent, format!("{command:?}"));
        if !self.is_answering() {
            return;
        }
        self.hear();
        match command {
            Command::SwitchTrackPower(power) => self.power(power),
            Command::SwitchOnConnectionWatchdog => {
                self.watchdog.heard_at = self.now().unwrap_or_default();
                self.watchdog.state = WatchdogState::On;
            }
            Command::Locomotive(address, command) => {
                self.locomotives.take(address, command);
                self.report_locomotive(address);
                return;
            }
            Command::Accessory(address, command) => {
                let heard = self.track.take(address, command);
                self.report_all(heard);
                return;
            }
            Command::ReportState => {
                let known = self.track.known();
                self.report_all(known);
            }
            _ => {}
        }
        self.report_power();
        if self.watchdog.offer != ConnectionWatchdog::None {
            self.report(Report::ConnectionWatchdog(self.watchdog.state));
        }
    }

    /// Takes the stop that the lane wrote after it had taken the connection `hold` times, and which
    /// voids every command up to `covers`.
    fn stop(&mut self, hold: u64, covers: CommandNumber) {
        let stop = [PeerFrame::StopLocomotives, PeerFrame::StopTrackPower];
        self.frames.extend(stop);
        self.stops.extend(self.now());
        if self.answers != Answers::AtOnce {
            return;
        }
        self.hear();
        self.covered = self.covered.max(covers);
        self.locomotives.stop();
        self.power(TrackPower::Off);
        self.report(Report::Stopped);
        if let Some(ways) = &self.ways {
            ways.confirmed.confirm(hold);
        }
    }

    /// Stops the layout with the stop key of the command station itself.
    pub(super) fn hold_own_stop(&mut self) {
        self.locomotives.stop();
        self.power(TrackPower::Off);
        if self.link != Link::Lost {
            self.raise(AlarmKind::StopHeld);
        }
        self.report(Report::Stopped);
    }

    pub(super) fn report_power(&mut self) {
        let support = self.ways.as_ref().map(|ways| ways.support);
        if support != Some(TrackPowerSupport::None) {
            self.report(Report::TrackPower(self.track_power));
        }
    }

    pub(super) fn report_locomotive(&mut self, address: LocomotiveAddress) {
        let reports = self.locomotives.reports(address);
        self.report_all(reports);
    }

    pub(super) fn report_all(&mut self, reports: impl IntoIterator<Item = Report>) {
        for report in reports {
            self.report(report);
        }
    }

    /// Tells what the command station says, which reaches nobody over a lost connection.
    pub(super) fn report(&mut self, report: Report) {
        if self.link != Link::Up {
            return;
        }
        let support = self.ways.as_ref().map(|ways| ways.support);
        let tells_power = support.is_some_and(|support| support != TrackPowerSupport::None);
        let has_power = match report {
            Report::TrackPower(power) => {
                self.reported_power = Some(power);
                power == TrackPower::On
            }
            Report::Stopped => {
                self.reported_power = tells_power.then_some(TrackPower::Off);
                false
            }
            Report::Motion(_, motion) => !tells_power && motion.speed != SpeedStep::STOP,
            Report::ConnectionWatchdog(_)
            | Report::Link(_)
            | Report::Functions(..)
            | Report::Accessory(..)
            | Report::Occupancy(..)
            | Report::RailCom(..)
            | _ => false,
        };
        if has_power {
            self.notice_undone_stop();
        }
        self.note(MessageDirection::Received, format!("{report:?}"));
        self.tell(report);
    }

    /// Takes back the confirmation of a stop that the lane still wants.
    fn notice_undone_stop(&mut self) {
        let is_undone = self.ways.as_ref().is_some_and(|ways| {
            let is_held = ways.gate.ticket().is_none();
            is_held && ways.confirmed.withdraw()
        });
        if is_undone {
            self.raise(AlarmKind::StopUndone);
        }
    }

    fn tell(&mut self, report: Report) {
        if let Some(at) = self.now() {
            let covers = self.covered;
            self.post
                .news
                .push(News::Event(Event { at, covers, report }));
            self.wake_couriers();
        }
    }

    /// Tells the protocol monitor what is sent or received.
    fn note(&mut self, direction: MessageDirection, text: String) {
        if let Some(at) = self.now() {
            self.post.news.push(News::Message(at, direction, text));
            self.wake_couriers();
        }
    }

    fn raise(&mut self, kind: AlarmKind) {
        if let Some(at) = self.now() {
            self.post.alarms.push(Alarm { at, kind });
            self.wake_couriers();
        }
    }

    pub(super) fn wake_couriers(&self) {
        let threads = self.ways.iter().flat_map(|ways| &ways.threads);
        threads.for_each(Thread::unpark);
    }
}
