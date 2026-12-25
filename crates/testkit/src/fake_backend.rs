// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station in memory, with the backend and the priority lane that drive it.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;

use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::AlarmSink;
use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::FrameGate;
use spwk_hal::api::Functions;
use spwk_hal::api::HEARTBEAT_LIMIT;
use spwk_hal::api::LinkState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::NotWritten;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::Sinks;
use spwk_hal::api::StopLane;
use spwk_hal::api::Ticket;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::WatchdogState;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;

use crate::fake_backend::fake_locomotives::Locomotives;

mod fake_locomotives;

/// How many commands wait in the queue of a [`FakeBackend`].
const QUEUE_SIZE: usize = 64;

/// Whether the command station does and confirms what it is told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Answers {
    /// At once.
    #[default]
    AtOnce,
    /// Not at all, as if it hung.
    Never,
}

/// Whether the command queue in front of the command station moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueueFlow {
    /// Every command goes out at once.
    #[default]
    Free,
    /// Commands wait, as they do behind a command station that takes in nothing.
    Blocked,
    /// One command goes out in each of these times, as to a slow command station.
    OnePer(Duration),
}

/// What reaches a command station.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerFrame {
    /// A command out of the queue.
    Command(Command),
    /// The stop of every locomotive.
    StopLocomotives,
    /// The end of the track power that follows the stop.
    StopTrackPower,
    /// A sign of life for its watchdog.
    Heartbeat,
}

/// The command station behind a [`FakeBackend`], as someone standing next to it sees it; its
/// clones are the same one.
#[derive(Clone, Debug)]
pub struct FakeStation {
    state: Arc<Mutex<Station>>,
}

#[derive(Debug)]
struct Station {
    track_power: TrackPower,
    answers: Answers,
    queue: QueueFlow,
    frames: Vec<PeerFrame>,
    /// When the last command went out.
    taken_at: Option<Timestamp>,
    /// When the stop of every locomotive arrived.
    stops: Vec<Timestamp>,
    watchdog: Watchdog,
    locomotives: Locomotives,
    link: LinkState,
    ways: Option<Ways>,
}

/// The watchdog over the connection.
#[derive(Clone, Copy, Debug)]
struct Watchdog {
    offer: ConnectionWatchdog,
    state: WatchdogState,
    heard_at: Timestamp,
}

/// The ways of a command station back to the program.
#[derive(Debug)]
struct Ways {
    support: TrackPowerSupport,
    clock: Box<dyn Clock>,
    events: Box<dyn EventSink>,
    alarms: Box<dyn AlarmSink>,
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

    fn lock(&self) -> MutexGuard<'_, Station> {
        let mut station = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        station.watch();
        station
    }
}

impl Station {
    /// Stops the layout when the heartbeats have ended.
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
            self.track_power = TrackPower::Off;
        }
    }

    fn hear_heartbeat(&mut self) {
        if let Some(ways) = &self.ways {
            self.watchdog.heard_at = ways.clock.now();
        }
    }

    fn now(&self) -> Option<Timestamp> {
        self.ways.as_ref().map(|ways| ways.clock.now())
    }

    /// Whether the queue in front of it lets a command through.
    fn is_ready(&self) -> bool {
        match self.queue {
            QueueFlow::Free => true,
            QueueFlow::Blocked => false,
            QueueFlow::OnePer(pause) => match (self.now(), self.taken_at) {
                (Some(now), Some(taken_at)) => now.since(taken_at) >= pause,
                _ => true,
            },
        }
    }

    fn take(&mut self, command: Command) {
        if self.link == LinkState::Lost {
            return;
        }
        self.taken_at = self.now();
        self.frames.push(PeerFrame::Command(command));
        if self.answers == Answers::Never {
            return;
        }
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
            Command::ReportState | _ => {}
        }
        self.report_power();
        if self.watchdog.offer != ConnectionWatchdog::None {
            self.report(Report::ConnectionWatchdog(self.watchdog.state));
        }
    }

    /// Returns whether it confirms the stop.
    fn stop(&mut self) -> bool {
        if self.link == LinkState::Lost {
            return false;
        }
        let stop = [PeerFrame::StopLocomotives, PeerFrame::StopTrackPower];
        self.frames.extend(stop);
        self.stops.extend(self.now());
        if self.answers == Answers::Never {
            return false;
        }
        self.locomotives.stop();
        self.track_power = TrackPower::Off;
        self.report(Report::Stopped);
        true
    }

    fn report_power(&self) {
        let support = self.ways.as_ref().map(|ways| ways.support);
        if support != Some(TrackPowerSupport::None) {
            self.report(Report::TrackPower(self.track_power));
        }
    }

    fn report_locomotive(&mut self, address: LocomotiveAddress) {
        for report in self.locomotives.reports(address) {
            self.report(report);
        }
    }

    fn raise(&self, kind: AlarmKind) {
        if let Some(ways) = &self.ways {
            let at = ways.clock.now();
            ways.alarms.raise(Alarm { at, kind });
        }
    }

    fn report(&self, report: Report) {
        if self.link == LinkState::Lost {
            return;
        }
        if let Some(ways) = &self.ways {
            let at = ways.clock.now();
            ways.events.report(Event { at, report });
        }
    }
}

/// A backend that drives a [`FakeStation`].
#[derive(Debug)]
pub struct FakeBackend {
    station: FakeStation,
    capabilities: Capabilities,
    gate: Arc<FrameGate>,
    queue: VecDeque<(Ticket, Command)>,
}

impl FakeBackend {
    /// Connects to `station`, tells `events` and `alarms` what it reports and offers `support`.
    #[must_use]
    pub fn connect(
        station: FakeStation,
        support: TrackPowerSupport,
        clock: Box<dyn Clock>,
        Sinks { events, alarms }: Sinks,
    ) -> (Self, FakeLane) {
        let mut state = station.lock();
        state.ways = Some(Ways {
            support,
            clock,
            events,
            alarms,
        });
        let capabilities = Capabilities::default()
            .with_track_power(support)
            .with_connection_watchdog(state.watchdog.offer)
            .with_driving(state.locomotives.support);
        drop(state);
        let gate = Arc::new(FrameGate::default());
        let lane = FakeLane {
            station: station.clone(),
            gate: Arc::clone(&gate),
            is_confirmed: AtomicBool::new(false),
        };
        let backend = Self {
            station,
            capabilities,
            gate,
            queue: VecDeque::new(),
        };
        (backend, lane)
    }

    /// Writes what waits, as the queue writer of a real backend does on a thread of its own.
    fn write_queue(&mut self) {
        let mut station = self.station.lock();
        while station.is_ready()
            && let Some((ticket, command)) = self.queue.pop_front()
        {
            if let Some(_frame) = self.gate.enter(ticket) {
                station.take(command);
            }
        }
    }
}

impl Backend for FakeBackend {
    fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    fn send(&mut self, command: Command) -> Result<(), Refusal> {
        let is_offered = match command {
            Command::SwitchTrackPower(_) => {
                self.capabilities.track_power == TrackPowerSupport::Switched
            }
            Command::SwitchOnConnectionWatchdog => {
                self.capabilities.connection_watchdog != ConnectionWatchdog::None
            }
            Command::Locomotive(_, command) => {
                Locomotives::offers(self.capabilities.driving, command)
            }
            Command::ReportState | _ => true,
        };
        if !is_offered {
            return Err(Refusal::Unsupported);
        }
        let ticket = self.gate.ticket().ok_or(Refusal::Stopped)?;
        // What a stop voided takes no room.
        self.queue.retain(|(old, _)| *old == ticket);
        if self.queue.len() >= QUEUE_SIZE {
            return Err(Refusal::Full);
        }
        self.queue.push_back((ticket, command));
        self.write_queue();
        Ok(())
    }
}

/// The priority lane of a [`FakeBackend`].
#[derive(Debug)]
pub struct FakeLane {
    station: FakeStation,
    gate: Arc<FrameGate>,
    is_confirmed: AtomicBool,
}

impl StopLane for FakeLane {
    fn hold(&mut self) {
        self.gate.hold();
        self.is_confirmed.store(false, Ordering::SeqCst);
    }

    fn is_clear(&self) -> bool {
        self.gate.is_clear()
    }

    fn write_stop(&mut self) -> Result<(), NotWritten> {
        if self.station.lock().stop() {
            self.is_confirmed.store(true, Ordering::SeqCst);
        }
        Ok(())
    }

    fn is_confirmed(&self) -> bool {
        self.is_confirmed.load(Ordering::SeqCst)
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        let mut station = self.station.lock();
        if station.link == LinkState::Lost {
            return Err(NotWritten);
        }
        station.frames.push(PeerFrame::Heartbeat);
        station.hear_heartbeat();
        Ok(())
    }

    fn release(&mut self) {
        self.gate.release();
    }
}

#[cfg(test)]
mod tests {
    use spwk_hal::api::FunctionNumber;

    use super::*;
    use crate::backend_contract::BackendFixture;
    use crate::backend_contract::check_backend;
    use crate::fake_clock::FakeClock;
    use crate::no_alarms::NoAlarms;

    struct Fixture {
        station: FakeStation,
        support: TrackPowerSupport,
    }

    impl BackendFixture for Fixture {
        type Backend = FakeBackend;
        type Lane = FakeLane;

        fn connect(&self, sinks: Sinks, clock: Box<dyn Clock>) -> (FakeBackend, FakeLane) {
            FakeBackend::connect(self.station.clone(), self.support, clock, sinks)
        }

        fn track_power(&self) -> TrackPower {
            self.station.track_power()
        }

        fn motion(&self, address: LocomotiveAddress) -> Motion {
            self.station.motion(address)
        }

        fn functions(&self, address: LocomotiveAddress) -> Functions {
            self.station.functions(address)
        }

        fn drive_by_hand(&self, address: LocomotiveAddress, motion: Motion) {
            self.station.drive_by_hand(address, motion);
        }

        fn frames(&self) -> Vec<PeerFrame> {
            self.station.frames()
        }

        fn stops(&self) -> Vec<Timestamp> {
            self.station.stops()
        }

        fn switch_by_hand(&self, power: TrackPower) {
            self.station.switch_by_hand(power);
        }

        fn set_queue(&self, queue: QueueFlow) {
            self.station.set_queue(queue);
        }

        fn hang(&self) {
            self.station.set_answers(Answers::Never);
        }

        fn press_stop_key(&self) {
            self.station.press_stop_key();
        }

        fn cut(&self) {
            self.station.cut();
        }

        fn restore(&self) {
            self.station.restore();
        }
    }

    #[test]
    fn keeps_the_contract_whatever_it_offers() {
        for support in [
            TrackPowerSupport::None,
            TrackPowerSupport::Reported,
            TrackPowerSupport::Switched,
        ] {
            for power in [TrackPower::Off, TrackPower::On] {
                let create = || Fixture {
                    station: FakeStation::new(power),
                    support,
                };
                assert_eq!(check_backend(create), Ok(()), "{support:?} {power:?}");
            }
        }
        for watchdog in [
            ConnectionWatchdog::OfTheStation,
            ConnectionWatchdog::WithHeartbeat,
        ] {
            let create = || Fixture {
                station: FakeStation::new(TrackPower::On).with_watchdog(watchdog),
                support: TrackPowerSupport::Switched,
            };
            assert_eq!(check_backend(create), Ok(()), "{watchdog:?}");
        }
        for last_function in [0, 28, 68].map(|number| FunctionNumber::new(number).unwrap()) {
            let support = DrivingSupport::ByAddress { last_function };
            let create = || Fixture {
                station: FakeStation::new(TrackPower::On).with_driving(support),
                support: TrackPowerSupport::Switched,
            };
            assert_eq!(check_backend(create), Ok(()), "{support:?}");
        }
    }

    #[test]
    fn a_station_that_waits_for_heartbeats_stops_without_them() {
        let clock = FakeClock::default();
        let station =
            FakeStation::new(TrackPower::On).with_watchdog(ConnectionWatchdog::WithHeartbeat);
        let (events, _heard) = std::sync::mpsc::channel();
        let sinks = Sinks {
            events: Box::new(Sink(events)),
            alarms: Box::new(NoAlarms),
        };
        let support = TrackPowerSupport::Switched;
        let (mut backend, mut lane) =
            FakeBackend::connect(station.clone(), support, Box::new(clock.clone()), sinks);
        clock.advance(HEARTBEAT_LIMIT);
        assert_eq!(station.track_power(), TrackPower::On);
        assert_eq!(backend.send(Command::SwitchOnConnectionWatchdog), Ok(()));
        clock.advance(HEARTBEAT_LIMIT / 2);
        assert_eq!(lane.write_heartbeat(), Ok(()));
        clock.advance(HEARTBEAT_LIMIT / 2);
        assert_eq!(station.track_power(), TrackPower::On);
        clock.advance(HEARTBEAT_LIMIT / 2);
        assert_eq!(station.track_power(), TrackPower::Off);
    }

    #[derive(Debug)]
    struct Sink(std::sync::mpsc::Sender<Event>);

    impl EventSink for Sink {
        fn report(&self, event: Event) {
            let _received = self.0.send(event);
        }
    }
}
