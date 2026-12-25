// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::time::Instant;

use spwk_hal::api::Report;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_runtime::api::LayoutPower;
use spwk_testkit::api::Answers;
use spwk_testkit::api::FakeBackend;
use spwk_testkit::api::FakeStation;

use super::*;
use crate::system_clock::SystemClock;

const ID: ConnectionId = ConnectionId::new(1);
const PATIENCE: Duration = Duration::from_secs(10);

fn with_station(station: &FakeStation, test: impl FnOnce(&mut RuntimeThread)) {
    thread::scope(|scope| {
        let clock = SystemClock::new();
        let mut thread = RuntimeThread::start(scope, clock, |sinks| {
            let station = station.clone();
            let support = TrackPowerSupport::Switched;
            let backend = FakeBackend::new(station, support, Box::new(clock), sinks(ID));
            vec![Connection {
                id: ID,
                name: "Station".to_owned(),
                backend: Box::new(backend),
            }]
        })
        .unwrap();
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
    let (_window, published) = mpsc::sync_channel(1);
    let flags = Arc::new(Flags::default());
    let sink = Inbox {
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
        published,
        snapshot: Snapshot::default(),
    };
    let off = Request::SwitchTrackPower(TrackPower::Off);
    assert_eq!(thread.ask(off), Err(OperationBusy));
}

#[test]
fn a_window_that_hangs_gets_the_newest_snapshot_in_the_end() {
    let (window, published) = mpsc::sync_channel(1);
    let mut offers = Publisher::new(window);
    let snapshot = |number| Snapshot {
        connections: vec![spwk_runtime::api::ConnectionState {
            id: ConnectionId::new(number),
            name: String::new(),
            capabilities: spwk_hal::api::Capabilities::default(),
            track_power: None,
            switching_to: None,
        }],
    };
    assert_eq!(offers.offer(snapshot(1)), None);
    assert_eq!(offers.offer(snapshot(2)), Some(OFFER_PAUSE));
    assert_eq!(offers.offer(snapshot(3)), Some(OFFER_PAUSE));
    assert_eq!(published.recv(), Ok(snapshot(1)));
    assert_eq!(offers.offer(snapshot(3)), None);
    assert_eq!(published.recv(), Ok(snapshot(3)));
    assert_eq!(offers.offer(snapshot(3)), None);
    assert!(published.try_recv().is_err());
}
