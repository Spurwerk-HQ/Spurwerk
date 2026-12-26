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

use super::*;
use crate::system_clock::SystemClock;

mod loss;
mod monitor;
mod supervision;

const PATIENCE: Duration = Duration::from_secs(10);
const ON: Command = Command::SwitchTrackPower(TrackPower::On);

#[derive(Debug)]
struct Deaf;

impl EventSink for Deaf {
    fn report(&self, _event: Event) {}
}

/// How late a stop may start here, on a busy computer or a virtual one that wakes its threads late. The
/// fault-injection suite measures the exact time.
const LATENESS: Duration = Duration::from_millis(500);

fn send(backend: &mut FakeBackend, command: Command) -> Result<(), Refusal> {
    let ticket = backend.ticket().ok_or(Refusal::Stopped)?;
    backend.send(command, ticket).map(drop)
}

/// Runs `test` with the path to one backend per station.
fn with_path(
    stations: &[&FakeStation],
    test: impl FnOnce(StartedPath<SystemClock>, Vec<FakeBackend>),
) {
    let clock = SystemClock::new();
    let inbox = AlarmInbox::new(Arc::default());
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
fn every_thread_that_stays_at_normal_priority_is_reported() {
    let is_refused = thread::spawn(priority::raise).join().unwrap().is_err();
    let station = FakeStation::new(TrackPower::On);
    with_path(&[&station], |started, _backends| {
        // The latch and one lane.
        assert_eq!(started.refused.len(), if is_refused { 2 } else { 0 });
    });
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
            assert_eq!(send(backend, ON), Ok(()));
        }
        trigger.trigger(StopInput::Shortcut);
        trigger.trigger(StopInput::Control);
        wait_for(&mut path, is_confirmed);
        let stop = path.state().stop.unwrap();
        for (station, backend) in [&first, &second].into_iter().zip(&mut backends) {
            assert_eq!(station.track_power(), TrackPower::Off);
            assert_eq!(send(backend, ON), Err(Refusal::Stopped));
        }

        path.release(stop.number);
        wait_for(&mut path, |state| state.stop.is_none());
        first.set_queue(QueueFlow::Free);
        let end = Instant::now() + PATIENCE;
        for backend in &mut backends {
            while send(backend, Command::ReportState).is_err() {
                assert!(Instant::now() < end, "the lane keeps the connection");
                thread::yield_now();
            }
        }
        let stopped = [PeerFrame::StopLocomotives, PeerFrame::StopTrackPower];
        let frames = first.frames();
        let (last, stops) = frames.split_last().unwrap();
        assert_eq!(*last, PeerFrame::Command(Command::ReportState));
        // A trigger that comes after the first write has the stop written again.
        let is_stop = |frames: &[PeerFrame]| frames == stopped;
        assert!(!stops.is_empty(), "{frames:?}");
        assert!(stops.chunks(stopped.len()).all(is_stop), "{frames:?}");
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
fn whoever_must_not_go_on_does_not_take_the_stop_before_for_the_own_one() {
    let station = FakeStation::new(TrackPower::On);
    with_path(&[&station], |mut started, _backends| {
        started.trigger.trigger(StopInput::Control);
        wait_for(&mut started.path, is_confirmed);
        station.set_answers(Answers::AllButStops);
        let wait = |limit| {
            started
                .trigger
                .trigger_and_wait(StopInput::SystemEnd, limit)
        };
        let without_an_answer = wait(Duration::from_millis(100));
        station.set_answers(Answers::AtOnce);
        let with_an_answer = wait(PATIENCE);
        assert_eq!(without_an_answer, StopOutcome::Unsettled);
        assert_eq!(with_an_answer, StopOutcome::Settled);
    });
}

/// Nobody answers any more once the path has ended.
#[test]
fn whoever_asks_after_the_end_of_the_path_does_not_wait() {
    let station = FakeStation::new(TrackPower::On);
    let mut trigger = None;
    with_path(&[&station], |started, _backends| {
        trigger = Some(started.trigger.clone());
    });
    let asked_at = Instant::now();
    let outcome = trigger
        .unwrap()
        .trigger_and_wait(StopInput::SystemEnd, PATIENCE);
    assert_eq!(outcome, StopOutcome::Unsettled);
    assert!(asked_at.elapsed() < PATIENCE);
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
fn the_path_ends_only_once_its_last_stop_is_out() {
    let station = FakeStation::new(TrackPower::On);
    with_path(&[&station], |started, _backends| {
        started.trigger.trigger(StopInput::Quit);
        drop(started);
    });
    assert_eq!(station.track_power(), TrackPower::Off);
}
