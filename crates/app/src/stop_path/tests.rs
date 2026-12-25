// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::time::Duration;
use std::time::Instant;

use spwk_emergency_stop::api::LaneProgress;
use spwk_emergency_stop::api::StopCause;
use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::HEARTBEAT_LIMIT;
use spwk_hal::api::Refusal;
use spwk_hal::api::Sinks;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_testkit::api::Answers;
use spwk_testkit::api::FakeBackend;
use spwk_testkit::api::FakeStation;
use spwk_testkit::api::NoMessages;
use spwk_testkit::api::PeerFrame;
use spwk_testkit::api::QueueFlow;
use spwk_testkit::api::measure_alone;

use super::*;
use crate::system_clock::SystemClock;

const PATIENCE: Duration = Duration::from_secs(10);
const ON: Command = Command::SwitchTrackPower(TrackPower::On);

#[derive(Debug)]
struct Deaf;

impl EventSink for Deaf {
    fn report(&self, _event: Event) {}
}

/// Runs `test` with the path to one backend per station.
fn with_path(
    stations: &[&FakeStation],
    test: impl FnOnce(StartedPath<SystemClock>, Vec<FakeBackend>),
) {
    let clock = SystemClock::new();
    let inbox = AlarmInbox::default();
    let connect = |(number, station): (u16, &&FakeStation)| {
        let station = FakeStation::clone(station);
        let support = TrackPowerSupport::Switched;
        let (alarm_sink, alarms) = inbox.sink(ConnectionId::new(number));
        let sinks = Sinks {
            events: Box::new(Deaf),
            alarms: alarm_sink,
            messages: Box::new(NoMessages),
        };
        let (backend, lane) = FakeBackend::connect(station, support, Box::new(clock), sinks);
        let lane = Lane {
            alarms,
            name: format!("Station {number}"),
            watchdog: backend.capabilities().connection_watchdog,
            writer: Box::new(lane),
        };
        (backend, lane)
    };
    let (backends, lanes) = (1..).zip(stations).map(connect).unzip();
    thread::scope(|scope| {
        let started = StopPath::start(scope, clock, inbox, lanes).unwrap();
        test(started, backends);
    });
}

fn wait_for(path: &mut StopPath, is_reached: impl Fn(&LatchState) -> bool) {
    let end = Instant::now() + PATIENCE;
    while !is_reached(path.state()) {
        assert!(Instant::now() < end, "{:?}", path.state());
        thread::sleep(Duration::from_millis(1));
    }
}

fn progress(state: &LatchState) -> Vec<LaneProgress> {
    state.lanes.iter().map(|lane| lane.progress).collect()
}

fn is_confirmed(state: &LatchState) -> bool {
    let is_confirmed = |progress: &LaneProgress| *progress == LaneProgress::Confirmed;
    state.stop.is_some() && progress(state).iter().all(is_confirmed)
}

#[test]
fn a_trigger_stops_every_backend_until_the_user_releases_it() {
    let (first, second) = (
        FakeStation::new(TrackPower::On),
        FakeStation::new(TrackPower::On),
    );
    with_path(&[&first, &second], |started, mut backends| {
        let StartedPath {
            mut path, trigger, ..
        } = started;
        assert_eq!(path.state().stop, None);
        first.set_queue(QueueFlow::Blocked);
        for backend in &mut backends {
            assert_eq!(backend.send(ON), Ok(()));
        }
        trigger.trigger(StopInput::Shortcut);
        trigger.trigger(StopInput::Control);
        wait_for(&mut path, is_confirmed);
        let stop = path.state().stop.unwrap();
        for (station, backend) in [&first, &second].into_iter().zip(&mut backends) {
            assert_eq!(station.track_power(), TrackPower::Off);
            assert_eq!(backend.send(ON), Err(Refusal::Stopped));
        }

        path.release(stop.number);
        wait_for(&mut path, |state| state.stop.is_none());
        first.set_queue(QueueFlow::Free);
        let end = Instant::now() + PATIENCE;
        for backend in &mut backends {
            while backend.send(Command::ReportState).is_err() {
                assert!(Instant::now() < end, "the lane keeps the connection");
                thread::yield_now();
            }
        }
        let stopped = [PeerFrame::StopLocomotives, PeerFrame::StopTrackPower];
        let asked = PeerFrame::Command(Command::ReportState);
        assert_eq!(first.frames(), [&stopped[..], &[asked]].concat());
        for station in [&first, &second] {
            assert_eq!(station.track_power(), TrackPower::Off);
        }
    });
}

#[test]
fn a_backend_that_hangs_delays_no_other_and_counts_as_lost() {
    let (hung, sound) = (
        FakeStation::new(TrackPower::On),
        FakeStation::new(TrackPower::On),
    );
    hung.set_answers(Answers::Never);
    with_path(&[&hung, &sound], |started, _backends| {
        let StartedPath {
            mut path, trigger, ..
        } = started;
        trigger.trigger(StopInput::Control);
        let sent = [LaneProgress::Sent, LaneProgress::Confirmed];
        wait_for(&mut path, |state| progress(state) == sent);
        let lost = [LaneProgress::Lost, LaneProgress::Confirmed];
        wait_for(&mut path, |state| progress(state) == lost);
        let stops = |frame: &&PeerFrame| **frame == PeerFrame::StopLocomotives;
        assert!(hung.frames().iter().filter(stops).count() > 1, "repeated");
        assert_eq!(sound.frames().iter().filter(stops).count(), 1);
    });
}

#[test]
fn the_latch_works_without_a_command_station() {
    with_path(&[], |started, _backends| {
        let StartedPath {
            mut path, trigger, ..
        } = started;
        trigger.trigger(StopInput::Control);
        wait_for(&mut path, |state| state.stop.is_some());
        let stop = path.state().stop.unwrap();
        assert_eq!(stop.cause, StopCause::Input(StopInput::Control));
        path.release(stop.number);
        wait_for(&mut path, |state| state.stop.is_none());
    });
}

#[test]
fn whoever_must_not_go_on_waits_until_every_station_has_stopped_or_counts_as_lost() {
    let (hung, sound) = (
        FakeStation::new(TrackPower::On),
        FakeStation::new(TrackPower::On),
    );
    with_path(&[&hung, &sound], |started, _backends| {
        let StartedPath {
            mut path, trigger, ..
        } = started;
        hung.set_answers(Answers::Never);
        assert_eq!(
            trigger.trigger_and_wait(StopInput::SystemEnd, Duration::from_millis(100)),
            StopOutcome::Unsettled
        );
        let end = trigger.trigger_and_wait(StopInput::SystemEnd, PATIENCE);
        assert_eq!(end, StopOutcome::Settled);
        assert_eq!(sound.track_power(), TrackPower::Off);
        let settled = [LaneProgress::Lost, LaneProgress::Confirmed];
        wait_for(&mut path, |state| progress(state) == settled);
        let stop = path.state().stop.unwrap();
        assert_eq!(stop.cause, StopCause::Input(StopInput::SystemEnd));
    });
}

#[test]
fn without_a_command_station_nobody_waits() {
    with_path(&[], |started, _backends| {
        let outcome = started
            .trigger
            .trigger_and_wait(StopInput::SystemEnd, PATIENCE);
        assert_eq!(outcome, StopOutcome::Settled);
    });
}

/// How often a thread in a test gives a sign of life.
const BEAT_PAUSE: Duration = Duration::from_millis(100);

/// How late a stop may start here, on a busy computer or a virtual one that wakes its threads late. The
/// fault-injection suite measures the exact time.
const LATENESS: Duration = Duration::from_millis(500);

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
        assert_eq!(backends[0].send(on), Ok(()));
        thread::sleep(2 * HEARTBEAT_LIMIT);
        assert_eq!(station.track_power(), TrackPower::On);
        let beats = |frame: &&PeerFrame| **frame == PeerFrame::Heartbeat;
        assert!(station.frames().iter().filter(beats).count() > 4);
        drop(started);
        thread::sleep(HEARTBEAT_LIMIT + LATENESS);
        assert_eq!(station.track_power(), TrackPower::Off);
    });
}

fn is_released(state: &LatchState) -> bool {
    state.stop.is_none()
}

#[test]
fn a_stop_at_one_command_station_stops_every_other() {
    let (pressed, other) = (
        FakeStation::new(TrackPower::On),
        FakeStation::new(TrackPower::On),
    );
    with_path(&[&pressed, &other], |mut started, _backends| {
        pressed.press_stop_key();
        wait_for(&mut started.path, is_confirmed);
        let stop = started.path.state().stop.unwrap();
        assert_eq!(stop.cause, StopCause::Station(ConnectionId::new(1)));
        assert_eq!(other.track_power(), TrackPower::Off);
        // The confirmation of the program's own stop is no new one.
        started.path.release(stop.number);
        wait_for(&mut started.path, is_released);
        thread::sleep(LATENESS);
        assert_eq!(started.path.state().stop, None);
    });
}

#[test]
fn a_lost_command_station_stops_the_layout_and_gets_the_stop_when_it_returns() {
    let (lost, other) = (
        FakeStation::new(TrackPower::On),
        FakeStation::new(TrackPower::On),
    );
    with_path(&[&lost, &other], |mut started, mut backends| {
        lost.cut();
        let halfway = [LaneProgress::Lost, LaneProgress::Confirmed];
        wait_for(&mut started.path, |state| progress(state) == halfway);
        let stop = started.path.state().stop.unwrap();
        assert_eq!(stop.cause, StopCause::LostConnection(ConnectionId::new(1)));
        assert_eq!(lost.track_power(), TrackPower::On, "nothing reaches it");

        started.path.release(stop.number);
        wait_for(&mut started.path, is_released);
        assert_eq!(backends[0].send(ON), Err(Refusal::Stopped));
        lost.restore();
        let end = Instant::now() + PATIENCE;
        while lost.track_power() != TrackPower::Off {
            assert!(Instant::now() < end, "{:?}", lost.frames());
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(started.path.state().stop, None);
    });
}

#[test]
fn a_command_station_that_is_lost_without_track_power_stops_nothing() {
    let (lost, other) = (
        FakeStation::new(TrackPower::Off),
        FakeStation::new(TrackPower::On),
    );
    with_path(&[&lost, &other], |mut started, _backends| {
        lost.cut();
        thread::sleep(LATENESS);
        assert_eq!(started.path.state().stop, None);
        assert_eq!(other.track_power(), TrackPower::On);
    });
}

#[test]
fn the_path_ends_only_once_its_last_stop_is_out() {
    let station = FakeStation::new(TrackPower::On);
    with_path(&[&station], |started, _backends| {
        started.trigger.trigger(StopInput::Quit);
        drop(started);
    });
    assert_eq!(station.track_power(), TrackPower::Off);
}
