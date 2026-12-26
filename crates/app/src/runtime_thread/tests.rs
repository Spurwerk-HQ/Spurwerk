// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::time::Instant;

use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::CommandNumber;
use spwk_hal::api::FrameGate;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::Sinks;
use spwk_hal::api::Ticket;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_runtime::api::LayoutPower;
use spwk_runtime::api::StopKey;
use spwk_testkit::api::Answers;
use spwk_testkit::api::FakeBackend;
use spwk_testkit::api::FakeStation;
use spwk_testkit::api::NoAlarms;
use spwk_testkit::api::NoMessages;

use super::*;
use crate::stop_path::AlarmInbox;
use crate::stop_path::StopPath;
use crate::system_clock::SystemClock;

const ID: ConnectionId = ConnectionId::new(1);
const PATIENCE: Duration = Duration::from_secs(10);

/// A backend that answers a question while it is asked, with more than one event.
#[derive(Debug)]
struct EagerBackend {
    events: Box<dyn EventSink>,
    gate: FrameGate,
    questions: Arc<AtomicU64>,
}

impl Backend for EagerBackend {
    fn capabilities(&self) -> Capabilities {
        let mut capabilities = Capabilities::default();
        capabilities.track_power = TrackPowerSupport::Reported;
        capabilities
    }

    fn ticket(&self) -> Option<Ticket> {
        self.gate.ticket()
    }

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<CommandNumber, Refusal> {
        if command == Command::ReportState {
            self.questions.fetch_add(1, Ordering::SeqCst);
            for _ in 0..3 {
                self.events.report(power(TrackPower::Off));
            }
        }
        self.gate.number(ticket).ok_or(Refusal::Stopped)
    }
}

fn power(power: TrackPower) -> Event {
    Event {
        at: SystemClock::new().now(),
        covers: CommandNumber::default(),
        report: Report::TrackPower(power),
    }
}

fn with_station(station: &FakeStation, test: impl FnOnce(&mut RuntimeThread)) {
    let inbox = RuntimeInbox::new(Arc::default());
    let (station, support) = (station.clone(), TrackPowerSupport::Switched);
    let sinks = Sinks {
        events: inbox.sink(ID),
        alarms: Box::new(NoAlarms),
        messages: Box::new(NoMessages),
    };
    let clock = Box::new(SystemClock::new());
    let (backend, _lane) = FakeBackend::connect(station, support, clock, sinks);
    with_backend(inbox, backend, test);
}

fn with_backend(
    inbox: RuntimeInbox,
    backend: impl Backend + 'static,
    test: impl FnOnce(&mut RuntimeThread),
) {
    thread::scope(|scope| {
        let clock = SystemClock::new();
        let connection = Connection {
            id: ID,
            name: "Station".to_owned(),
            stop_key: StopKey::default(),
            backend: Box::new(backend),
        };
        let path =
            StopPath::start(scope, clock, AlarmInbox::new(Arc::default()), Vec::new()).unwrap();
        let watch = (clock, path.hearts.runtime);
        let (mut thread, _end) =
            RuntimeThread::start(scope, watch, inbox, vec![connection]).unwrap();
        test(&mut thread);
    });
}

fn wait_for(thread: &mut RuntimeThread, expected: LayoutPower) {
    let end = Instant::now() + PATIENCE;
    while thread.snapshot().track_power() != expected {
        assert!(Instant::now() < end, "{:?}", thread.snapshot());
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn the_program_starts_without_track_power_and_switches_it_when_asked() {
    let station = FakeStation::new(TrackPower::On);
    with_station(&station, |thread| {
        wait_for(thread, LayoutPower::Off);
        assert_eq!(station.track_power(), TrackPower::Off);
        let on = Request::SwitchTrackPower(TrackPower::On);
        assert_eq!(thread.ask(on), Ok(()));
        wait_for(thread, LayoutPower::On);
        assert_eq!(station.track_power(), TrackPower::On);
    });
}

#[test]
fn a_silent_station_leaves_the_state_unknown_after_the_limit() {
    let station = FakeStation::new(TrackPower::Off);
    station.set_answers(Answers::Never);
    with_station(&station, |thread| {
        wait_for(thread, LayoutPower::SwitchingOff);
        wait_for(thread, LayoutPower::Unknown);
    });
}

#[test]
fn a_full_inbox_refuses_requests_and_remembers_lost_events() {
    let (inbox, _waiting) = mpsc::sync_channel(0);
    let (_window, snapshot) = latest_value(Snapshot::default());
    let flags = Arc::new(Flags::default());
    let sink = ConnectionSink {
        connection: ID,
        messages: inbox.clone(),
        flags: Arc::clone(&flags),
    };
    sink.report(Event {
        at: SystemClock::new().now(),
        covers: CommandNumber::default(),
        report: Report::TrackPower(TrackPower::On),
    });
    assert_eq!(flags.lost_events.load(Ordering::SeqCst), 1);
    let mut thread = RuntimeThread {
        inbox,
        flags,
        turns: Arc::default(),
        snapshot,
    };
    assert!(!thread.snapshot().may_run_on(), "it is not told yet");
    assert!(thread.may_run_on(), "a lost event may be about power");
    let off = Request::SwitchTrackPower(TrackPower::Off);
    assert_eq!(thread.ask(off), Err(OperationBusy));
}

#[test]
fn lost_events_are_asked_for_once_and_not_for_every_message_that_waits() {
    let inbox = RuntimeInbox::new(Arc::default());
    let early = inbox.sink(ID);
    for _ in 0..2 * INBOX_SIZE {
        early.report(power(TrackPower::On));
    }
    let questions = Arc::<AtomicU64>::default();
    let backend = EagerBackend {
        events: inbox.sink(ID),
        gate: FrameGate::default(),
        questions: Arc::clone(&questions),
    };
    with_backend(inbox, backend, |thread| {
        wait_for(thread, LayoutPower::Off);
        // The first one belongs to the start.
        assert_eq!(questions.load(Ordering::SeqCst), 2);
    });
}

#[test]
fn a_report_that_still_waits_ends_the_certainty_that_no_track_has_power() {
    let inbox = RuntimeInbox::new(Arc::default());
    inbox.flags.layout.end_work(LayoutState::Off, 0);
    let watch = LayoutWatch(Arc::clone(&inbox.flags));
    assert_eq!(watch.state(), LayoutState::Off);
    inbox.sink(ID).report(Event {
        at: SystemClock::new().now(),
        covers: CommandNumber::default(),
        report: Report::TrackPower(TrackPower::On),
    });
    assert_eq!(watch.state(), LayoutState::MayRunOn);
}
