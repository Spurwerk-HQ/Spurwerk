// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Signs of life, of the threads and for the command stations.

use spwk_emergency_stop::api::StopNumber;
use spwk_hal::api::HEARTBEAT_LIMIT;
use spwk_testkit::api::measure_alone;

use super::*;
/// How often a thread in a test gives a sign of life.
const BEAT_PAUSE: Duration = Duration::from_millis(100);

#[test]
fn a_thread_that_falls_silent_stops_the_layout_at_its_limit() {
    for silent in Watched::ALL {
        let station = FakeStation::new(TrackPower::On);
        let measure = |started: StartedPath<SystemClock>, _backends| {
            let StartedPath {
                mut path, hearts, ..
            } = started;
            let start = Instant::now();
            hearts.runtime.beat();
            hearts.windows.beat();
            while path.state().stop.is_none() {
                assert!(start.elapsed() < PATIENCE, "no stop");
                if silent != Watched::Runtime {
                    hearts.runtime.beat();
                }
                if silent != Watched::Windows {
                    hearts.windows.beat();
                }
                thread::sleep(BEAT_PAUSE);
            }
            let elapsed = start.elapsed();
            assert!(elapsed >= silent.limit(), "{silent:?} {elapsed:?}");
            assert!(
                elapsed < silent.limit() + BEAT_PAUSE + LATENESS,
                "{elapsed:?}"
            );
            let stop = path.state().stop.unwrap();
            assert_eq!(stop.cause, StopCause::Silence(silent));
            wait_for(&mut path, is_confirmed);
            assert_eq!(station.track_power(), TrackPower::Off);
        };
        measure_alone(|| with_path(&[&station], measure));
    }
}

#[test]
fn nobody_is_watched_without_a_command_station() {
    with_path(&[], |started, _backends| {
        let StartedPath {
            mut path, hearts, ..
        } = started;
        hearts.runtime.beat();
        thread::sleep(Watched::Runtime.limit() + LATENESS);
        assert_eq!(path.state().stop, None);
    });
}

#[test]
fn a_command_station_that_waits_for_signs_of_life_gets_them_until_the_path_ends() {
    let station = FakeStation::new(TrackPower::On).with_watchdog(ConnectionWatchdog::WithHeartbeat);
    with_path(&[&station], |started, mut backends| {
        let on = Command::SwitchOnConnectionWatchdog;
        assert_eq!(send(&mut backends[0], on), Ok(()));
        thread::sleep(2 * HEARTBEAT_LIMIT);
        assert_eq!(station.track_power(), TrackPower::On);
        let beats = |frame: &&PeerFrame| **frame == PeerFrame::Heartbeat;
        assert!(station.frames().iter().filter(beats).count() > 4);
        drop(started);
        thread::sleep(HEARTBEAT_LIMIT + LATENESS);
        assert_eq!(station.track_power(), TrackPower::Off);
    });
}

#[test]
fn a_sign_of_life_that_waits_goes_out_after_the_stop() {
    let station = FakeStation::new(TrackPower::On).with_watchdog(ConnectionWatchdog::WithHeartbeat);
    let clock = SystemClock::new();
    let inbox = AlarmInbox::new(Arc::default());
    let (sink, alarms) = inbox.sink(ConnectionId::new(1));
    let sinks = Sinks {
        events: Box::new(Deaf),
        alarms: sink,
        messages: Box::new(NoMessages),
    };
    let support = TrackPowerSupport::Switched;
    let (_backend, lane) = FakeBackend::connect(station.clone(), support, Box::new(clock), sinks);
    let lanes = [(ConnectionWatchdog::WithHeartbeat, alarms)];
    let slots = Slots::new(inbox.latch, inbox.turns, lanes);
    let slot = &slots.lanes[0];
    slot.hand(Some(StopNumber::FIRST));
    slot.beat();
    thread::scope(|scope| {
        scope.spawn(|| {
            slot.thread.register();
            lane_thread::run(Box::new(lane), slot, &slots, &clock);
        });
        let end = Instant::now() + PATIENCE;
        while !station.frames().contains(&PeerFrame::Heartbeat) {
            assert!(Instant::now() < end, "{:?}", station.frames());
            thread::sleep(Duration::from_millis(1));
        }
        slots.end();
    });
    assert_eq!(station.frames().first(), Some(&PeerFrame::StopLocomotives));
}
