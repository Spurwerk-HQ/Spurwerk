// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::time::Instant;

use spwk_hal::api::Report;
use spwk_hal::api::Sinks;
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

fn with_station(station: &FakeStation, test: impl FnOnce(&mut RuntimeThread)) {
    thread::scope(|scope| {
        let clock = SystemClock::new();
        let inbox = RuntimeInbox::new();
        let (station, support) = (station.clone(), TrackPowerSupport::Switched);
        let sinks = Sinks {
            events: inbox.sink(ID),
            alarms: Box::new(NoAlarms),
            messages: Box::new(NoMessages),
        };
        let (backend, _lane) = FakeBackend::connect(station, support, Box::new(clock), sinks);
        let connection = Connection {
            id: ID,
            name: "Station".to_owned(),
            stop_key: StopKey::default(),
            backend: Box::new(backend),
        };
        let path = StopPath::start(scope, clock, AlarmInbox::default(), Vec::new()).unwrap();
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
        report: Report::TrackPower(TrackPower::On),
    });
    assert!(flags.has_lost_events.load(Ordering::SeqCst));
    let mut thread = RuntimeThread {
        inbox,
        flags,
        snapshot,
    };
    let off = Request::SwitchTrackPower(TrackPower::Off);
    assert_eq!(thread.ask(off), Err(OperationBusy));
}
