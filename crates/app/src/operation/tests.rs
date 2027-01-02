// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::thread;
use std::time::Duration;
use std::time::Instant;

use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::StopInput;
use spwk_hal::api::Command;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_runtime::api::LayoutPower;
use spwk_runtime::api::Request;
use spwk_runtime::api::StopKey;
use spwk_testkit::api::Answers;
use spwk_testkit::api::FakeBackend;
use spwk_testkit::api::FakeStation;
use spwk_testkit::api::PeerFrame;
use spwk_testkit::api::QueueFlow;
use spwk_ui::api::LastStop as _;
use spwk_ui::api::OperationDesk as _;
use spwk_ui::api::StopDesk as _;
use spwk_ui::api::StopTrigger as _;
use spwk_ui::api::Supervision as _;

use super::*;
use crate::runtime_thread::LayoutState;
use crate::session_end;
use crate::session_end::WindowsEnd;
use crate::stop_path::StopOutcome;
use crate::system_clock::SystemClock;

mod stalled;

const PATIENCE: Duration = Duration::from_secs(10);

/// Runs `test` with the operation of `station`, whose track gets `power` first.
fn operate(
    station: &FakeStation,
    power: TrackPower,
    test: impl FnOnce(&mut Operation<SystemClock>),
) {
    let clock = SystemClock::new();
    run(clock, vec![plug(station, clock)], |_, mut operation| {
        set_power(&mut operation, power);
        test(&mut operation);
    })
    .unwrap();
}

/// Waits until the runtime is at rest and gives the track `power`.
fn set_power(operation: &mut Operation<SystemClock>, power: TrackPower) {
    wait_for(operation, LayoutPower::Off);
    let end = Instant::now() + PATIENCE;
    while operation.runtime.layout().state() != LayoutState::Off {
        assert!(Instant::now() < end, "the runtime is not at rest");
        thread::sleep(Duration::from_millis(1));
    }
    if power == TrackPower::On {
        let on = Request::SwitchTrackPower(TrackPower::On);
        assert_eq!(operation.runtime.ask(on), Ok(()));
        wait_for(operation, LayoutPower::On);
    }
}

fn plug(station: &FakeStation, clock: SystemClock) -> Plug<'_> {
    Plug {
        id: ConnectionId::new(1),
        name: "Station".to_owned(),
        stop_key: StopKey::default(),
        connect: Box::new(move |sinks| {
            let support = TrackPowerSupport::Switched;
            let (backend, lane) =
                FakeBackend::connect(station.clone(), support, Box::new(clock), sinks);
            (Box::new(backend), Box::new(lane))
        }),
    }
}

fn wait_for(operation: &mut Operation<SystemClock>, power: LayoutPower) {
    let end = Instant::now() + PATIENCE;
    while operation.runtime.snapshot().track_power() != power {
        assert!(Instant::now() < end, "{:?}", operation.runtime.snapshot());
        thread::sleep(Duration::from_millis(1));
    }
}

/// How often the stop was written; a confirmation that takes long has it repeated.
fn stops(station: &FakeStation) -> usize {
    let is_stop = |frame: &&PeerFrame| **frame == PeerFrame::StopLocomotives;
    station.frames().iter().filter(is_stop).count()
}

#[test]
fn a_layout_with_track_power_stops_when_the_program_ends_whatever_ends_it() {
    let station = FakeStation::new(TrackPower::Off);
    operate(&station, TrackPower::On, |_operation| {});
    assert_eq!(station.track_power(), TrackPower::Off);
    assert!(stops(&station) > 0);
}

#[test]
fn a_layout_without_track_power_is_left_alone_when_the_program_ends() {
    let station = FakeStation::new(TrackPower::Off);
    operate(&station, TrackPower::Off, |_operation| {});
    assert_eq!(stops(&station), 0);
}

#[test]
fn a_command_station_that_does_not_answer_holds_the_end_up_only_until_it_counts_as_lost() {
    let station = FakeStation::new(TrackPower::Off);
    let start = Instant::now();
    operate(&station, TrackPower::On, |_operation| {
        station.set_answers(Answers::Never);
    });
    assert!(stops(&station) > 1, "repeated");
    assert!(start.elapsed() < PATIENCE);
}

#[test]
fn the_runtime_knows_of_a_lost_connection_and_of_its_return() {
    let station = FakeStation::new(TrackPower::Off);
    operate(&station, TrackPower::On, |operation| {
        station.cut();
        wait_for(operation, LayoutPower::Unknown);
        station.restore();
        wait_for(operation, LayoutPower::Off);
        let end = Instant::now() + PATIENCE;
        while operation.stop.state().stop.is_none() {
            assert!(Instant::now() < end, "the stop of the lost connection");
            thread::sleep(Duration::from_millis(1));
        }
    });
}

#[test]
fn the_end_of_the_session_stops_only_a_layout_that_may_run_on() {
    for (power, may_run_on) in [(TrackPower::On, true), (TrackPower::Off, false)] {
        let station = FakeStation::new(TrackPower::Off);
        operate(&station, power, |operation| {
            let layout = operation.runtime.layout();
            let outcome =
                session_end::stop_layout(&operation.trigger, &layout, StopInput::SystemEnd);
            assert_eq!(outcome, StopOutcome::Settled);
            assert_eq!(stops(&station) > 0, may_run_on, "{power:?}");
            assert_eq!(station.track_power(), TrackPower::Off);
        });
    }
}

/// The program may end there without dropping anything, as after a quit from the Dock of macOS.
#[test]
fn windows_that_go_stop_only_a_layout_that_may_run_on() {
    for (power, may_run_on) in [(TrackPower::On, true), (TrackPower::Off, false)] {
        let station = FakeStation::new(TrackPower::Off);
        operate(&station, power, |operation| {
            let end = WindowsEnd::new(operation.trigger.clone(), operation.runtime.layout());
            end.stop_layout();
            assert_eq!(stops(&station) > 0, may_run_on, "{power:?}");
            assert_eq!(station.track_power(), TrackPower::Off);
        });
    }
}

/// Nothing but the missing answers says that the connection is lost.
#[test]
fn a_command_station_that_falls_silent_stops_the_layout() {
    let station = FakeStation::new(TrackPower::Off);
    operate(&station, TrackPower::On, |operation| {
        station.set_answers(Answers::Never);
        let off = Request::SwitchTrackPower(TrackPower::Off);
        assert_eq!(operation.runtime.ask(off), Ok(()));
        let end = Instant::now() + PATIENCE;
        while operation.stop.state().stop.is_none() {
            assert!(Instant::now() < end, "{:?}", station.frames());
            operation.windows.beat();
            thread::sleep(Duration::from_millis(1));
        }
        let stop = operation.stop.state().stop.unwrap();
        let lost = StopCause::LostConnection(ConnectionId::new(1));
        assert_eq!(stop.cause, lost);
    });
}

/// Someone switches the track on again at the command station itself, past the stop.
#[test]
fn a_stop_that_the_command_station_undid_is_written_again() {
    let station = FakeStation::new(TrackPower::Off);
    operate(&station, TrackPower::On, |operation| {
        operation.trigger.trigger(StopInput::Control);
        wait_for_confirmation(operation);
        for count in 2..4 {
            station.switch_by_hand(TrackPower::On);
            wait_until(|| stops(&station) == count);
            assert_eq!(station.track_power(), TrackPower::Off);
            wait_for_confirmation(operation);
        }
    });
}

#[test]
fn a_stop_that_is_asked_for_again_reaches_the_command_station_again() {
    let station = FakeStation::new(TrackPower::Off);
    operate(&station, TrackPower::On, |operation| {
        operation.trigger.trigger(StopInput::Control);
        wait_for_confirmation(operation);
        let stop = operation.stop.state().stop;
        operation.trigger.trigger(StopInput::Shortcut);
        wait_until(|| stops(&station) == 2);
        assert_eq!(operation.stop.state().stop, stop, "it is the same stop");
    });
}

/// Lets the writer of the queue stand still in the middle of the frame that switches the power.
fn stall_frame(operation: &mut Operation<SystemClock>, station: &FakeStation, power: TrackPower) {
    station.set_queue(QueueFlow::Stalled);
    let switch = Request::SwitchTrackPower(power);
    assert_eq!(operation.runtime.ask(switch), Ok(()));
    wait_until(|| station.is_frame_stalled());
}

/// The user holds the keys down while the queue does not finish its frame.
#[test]
fn a_stop_that_is_asked_for_again_and_again_arrives_all_the_same() {
    let station = FakeStation::new(TrackPower::Off);
    operate(&station, TrackPower::On, |operation| {
        stall_frame(operation, &station, TrackPower::Off);
        let end = Instant::now() + PATIENCE;
        while stops(&station) == 0 {
            operation.trigger.trigger(StopInput::Shortcut);
            if Instant::now() > end {
                station.set_queue(QueueFlow::Free);
                panic!("no stop arrived");
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(station.track_power(), TrackPower::Off);
        station.set_queue(QueueFlow::Free);
        wait_for_confirmation(operation);
    });
}

#[test]
fn a_power_command_that_a_stop_overtakes_never_reaches_the_track() {
    let station = FakeStation::new(TrackPower::Off);
    operate(&station, TrackPower::Off, |operation| {
        stall_frame(operation, &station, TrackPower::On);
        operation.trigger.trigger(StopInput::Control);
        wait_until(|| stops(&station) > 0);
        station.set_queue(QueueFlow::Free);
        wait_for_confirmation(operation);
        let on = Command::SwitchTrackPower(TrackPower::On);
        assert!(!station.received().contains(&on), "{:?}", station.frames());
    });
}

/// The frame was too far on to be given up.
#[test]
fn a_power_command_that_arrives_after_the_stop_is_stopped_again() {
    let station = FakeStation::new(TrackPower::Off).with_void_frames();
    operate(&station, TrackPower::Off, |operation| {
        stall_frame(operation, &station, TrackPower::On);
        operation.trigger.trigger(StopInput::Control);
        wait_until(|| stops(&station) > 0);
        assert!(!operation.stop.state().is_confirmed());
        station.set_queue(QueueFlow::Free);
        wait_for_confirmation(operation);
        let on = PeerFrame::Command(Command::SwitchTrackPower(TrackPower::On));
        let frames = station.frames();
        let after = frames.iter().skip_while(|frame| **frame != on);
        assert!(
            after
                .copied()
                .any(|frame| frame == PeerFrame::StopTrackPower)
        );
        assert_eq!(station.track_power(), TrackPower::Off);
    });
}

#[test]
fn a_connection_that_is_lost_before_its_power_was_known_stops_the_layout() {
    let [silent, other] = [(); 2].map(|()| FakeStation::new(TrackPower::Off));
    silent.set_answers(Answers::Never);
    let clock = SystemClock::new();
    let second = Plug {
        id: ConnectionId::new(2),
        ..plug(&other, clock)
    };
    run(
        clock,
        vec![plug(&silent, clock), second],
        |_, mut operation| {
            let mut power_of_other = || {
                let connections = &operation.runtime.snapshot().connections;
                connections.get(1).and_then(|one| one.track_power)
            };
            // The runtime switches it off itself at the start.
            wait_until(|| power_of_other() == Some(TrackPower::Off));
            other.switch_by_hand(TrackPower::On);
            wait_until(|| power_of_other() == Some(TrackPower::On));
            silent.cut();
            wait_until(|| stops(&other) > 0);
            wait_until(|| other.track_power() == TrackPower::Off);
        },
    )
    .unwrap();
}

fn wait_until(mut is_reached: impl FnMut() -> bool) {
    let end = Instant::now() + PATIENCE;
    while !is_reached() {
        assert!(Instant::now() < end);
        thread::sleep(Duration::from_millis(1));
    }
}

fn wait_for_confirmation(operation: &mut Operation<SystemClock>) {
    let end = Instant::now() + PATIENCE;
    while !operation.stop.state().is_confirmed() {
        assert!(Instant::now() < end, "{:?}", operation.stop.state());
        thread::sleep(Duration::from_millis(1));
    }
}
