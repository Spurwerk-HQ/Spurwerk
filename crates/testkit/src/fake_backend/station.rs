// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a command station in memory is and does.
//!
//! Nothing here calls a sink: whatever the program has to learn waits for the
//! [couriers](crate::fake_backend::courier), so that nobody holds the station meanwhile.

use std::mem;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread::Thread;

use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::CONNECTION_LIMIT;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Event;
use spwk_hal::api::FrameGate;
use spwk_hal::api::HEARTBEAT_LIMIT;
use spwk_hal::api::LinkState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::MessageDirection;
use spwk_hal::api::Report;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::WatchdogState;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::TimeSlot;
use spwk_shared_kernel::api::Timestamp;

use crate::fake_backend::Answers;
use crate::fake_backend::PeerFrame;
use crate::fake_backend::QueueFlow;
use crate::fake_backend::fake_locomotives::Locomotives;
use crate::fake_backend::fake_track::Track;

#[derive(Debug)]
pub(super) struct Station {
    pub(super) track_power: TrackPower,
    pub(super) answers: Answers,
    pub(super) queue: QueueFlow,
    pub(super) frames: Vec<PeerFrame>,
    /// When the last command went out.
    taken_at: Option<Timestamp>,
    /// When the stop of every locomotive arrived.
    pub(super) stops: Vec<Timestamp>,
    pub(super) watchdog: Watchdog,
    pub(super) locomotives: Locomotives,
    pub(super) track: Track,
    cable: Cable,
    /// Whether the backend counts the connection as lost.
    link: LinkState,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cable {
    Plugged,
    Cut,
}

/// The connection to the program.
#[derive(Debug)]
pub(super) struct Ways {
    pub(super) support: TrackPowerSupport,
    pub(super) clock: Box<dyn Clock>,
    pub(super) gate: Arc<FrameGate>,
    /// When the command station last answered.
    pub(super) heard_at: Arc<TimeSlot>,
    /// The couriers.
    pub(super) threads: Vec<Thread>,
    /// How many couriers are on their way. It lives as long as this connection.
    pub(super) under_way: Arc<AtomicUsize>,
}

/// What waits for the couriers.
#[derive(Debug, Default)]
pub(super) struct Post {
    alarms: Vec<Alarm>,
    news: Vec<News>,
}

/// What the program learns beside the alarms, in its order.
#[derive(Debug)]
pub(super) enum News {
    Event(Event),
    Message(Timestamp, MessageDirection, String),
}

impl Post {
    pub(super) fn take_alarms(&mut self) -> Vec<Alarm> {
        mem::take(&mut self.alarms)
    }

    pub(super) fn take_news(&mut self) -> Vec<News> {
        mem::take(&mut self.news)
    }
}

impl Station {
    pub(super) fn new(track_power: TrackPower) -> Self {
        Self {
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
            cable: Cable::Plugged,
            link: LinkState::Up,
            ways: None,
            post: Post::default(),
        }
    }

    /// Stops the layout when the heartbeats have ended.
    pub(super) fn watch(&mut self) {
        let Watchdog {
            offer,
            state,
            heard_at,
        } = self.watchdog;
        let is_waiting = offer == ConnectionWatchdog::WithHeartbeat && state == WatchdogState::On;
        let silence = |ways: &Ways| ways.clock.now().since(heard_at);
        let is_silent = self.ways.as_ref().map(silence) >= Some(HEARTBEAT_LIMIT);
        if is_waiting && is_silent {
            self.track_power = TrackPower::Off;
        }
    }

    /// Asks the command station for a sign of life, as a backend does whose peer has nothing to
    /// say, and notices when it has been silent for too long and when it answers again.
    pub(super) fn poll(&mut self) {
        let Some(ways) = &self.ways else {
            return;
        };
        let now = ways.clock.now();
        let silence = now.since(ways.heard_at.get().unwrap_or_default());
        if self.is_answering() {
            self.hear();
            self.regain();
        } else if silence >= CONNECTION_LIMIT {
            self.lose();
        }
    }

    fn is_answering(&self) -> bool {
        self.cable == Cable::Plugged && self.answers != Answers::Never
    }

    /// Notes that it answered.
    fn hear(&self) {
        if let Some(ways) = &self.ways {
            ways.heard_at.replace(Some(ways.clock.now()));
        }
    }

    /// Cuts the cable, which the backend notices at once.
    pub(super) fn cut(&mut self) {
        self.lose();
        self.cable = Cable::Cut;
    }

    pub(super) fn plug_in(&mut self) {
        self.cable = Cable::Plugged;
        self.poll();
    }

    /// Whether a frame reaches it.
    pub(super) fn is_plugged_in(&self) -> bool {
        self.cable == Cable::Plugged
    }

    /// The backend gives the connection up; nothing that waits goes out any more.
    fn lose(&mut self) {
        if self.link == LinkState::Lost {
            return;
        }
        self.link = LinkState::Lost;
        self.void_tickets();
        let support = self.ways.as_ref().map(|ways| ways.support);
        let is_known = support.is_some_and(|support| support != TrackPowerSupport::None);
        let track_power = is_known.then_some(self.track_power);
        self.raise(AlarmKind::ConnectionLost { track_power });
        self.report_link();
    }

    /// The backend takes the connection up again.
    fn regain(&mut self) {
        if self.link == LinkState::Up {
            return;
        }
        self.link = LinkState::Up;
        self.void_tickets();
        self.raise(AlarmKind::ConnectionReturned);
        self.report_link();
    }

    fn void_tickets(&self) {
        if let Some(ways) = &self.ways {
            ways.gate.void_tickets();
        }
    }

    pub(super) fn hear_heartbeat(&mut self) {
        if let Some(ways) = &self.ways {
            self.watchdog.heard_at = ways.clock.now();
        }
    }

    /// Whether the program has heard everything that it said.
    pub(super) fn is_heard(&self) -> bool {
        let is_under_way = |ways: &Ways| ways.under_way.load(Ordering::SeqCst) > 0;
        let is_empty = self.post.alarms.is_empty() && self.post.news.is_empty();
        is_empty && !self.ways.as_ref().is_some_and(is_under_way)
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
            QueueFlow::Free => true,
            QueueFlow::Blocked => false,
            QueueFlow::OnePer(pause) => match (self.now(), self.taken_at) {
                (Some(now), Some(taken_at)) => now.since(taken_at) >= pause,
                _ => true,
            },
        }
    }

    pub(super) fn take(&mut self, command: Command) {
        if self.link == LinkState::Lost || !self.is_plugged_in() {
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
            Command::SwitchTrackPower(power) => self.track_power = power,
            Command::SwitchOnConnectionWatchdog => {
                self.hear_heartbeat();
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

    /// Returns whether it confirms the stop.
    pub(super) fn stop(&mut self) -> bool {
        if !self.is_plugged_in() {
            return false;
        }
        let stop = [PeerFrame::StopLocomotives, PeerFrame::StopTrackPower];
        self.frames.extend(stop);
        self.stops.extend(self.now());
        if self.answers != Answers::AtOnce {
            return false;
        }
        self.hear();
        self.locomotives.stop();
        self.track_power = TrackPower::Off;
        self.report(Report::Stopped);
        true
    }

    /// Stops the layout with the stop key of the command station itself.
    pub(super) fn hold_own_stop(&mut self) {
        self.locomotives.stop();
        self.track_power = TrackPower::Off;
        if self.link == LinkState::Up {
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
        if self.link == LinkState::Up {
            self.note(MessageDirection::Received, format!("{report:?}"));
            self.tell(report);
        }
    }

    /// Tells whether the command station answers, which the backend itself knows.
    pub(super) fn report_link(&mut self) {
        self.tell(Report::Link(self.link));
    }

    fn tell(&mut self, report: Report) {
        if let Some(at) = self.now() {
            self.post.news.push(News::Event(Event { at, report }));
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
