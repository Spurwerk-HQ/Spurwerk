// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_testkit::api::FakePeer;
use spwk_testkit::api::FakeStation;

use super::*;
use crate::fault_injection::rig::Interrupted;
use crate::fault_injection::rig::Situation;

/// The command station in memory.
fn station() -> FakePeer {
    let driving = DrivingSupport::ByAddress {
        last_function: FunctionNumber::new(28).unwrap(),
    };
    FakePeer {
        station: FakeStation::new(TrackPower::On).with_driving(driving),
        support: TrackPowerSupport::Switched,
    }
}

/// The command station in memory whose queue finishes every frame that it has begun.
fn careless() -> FakePeer {
    let FakePeer { station, support } = station();
    let station = station.with_void_frames();
    FakePeer { station, support }
}

#[test]
fn a_stop_arrives_while_the_windows_are_blocked() {
    let result = check_cause(
        station,
        Sabotage::None,
        (Cause::Shortcut, Fault::BlockedWindows),
    );
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_while_the_runtime_hangs() {
    let result = check_cause(
        station,
        Sabotage::None,
        (Cause::Shortcut, Fault::HungRuntime),
    );
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_while_every_queue_is_full() {
    let result = check_cause(
        station,
        Sabotage::None,
        (Cause::Shortcut, Fault::FullQueues),
    );
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_under_high_load() {
    let result = check_cause(station, Sabotage::None, (Cause::Shortcut, Fault::HighLoad));
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_at_a_slow_command_station() {
    let result = check_cause(station, Sabotage::None, (Cause::Shortcut, Fault::SlowPeer));
    assert_eq!(result, Ok(()));
}

#[test]
fn a_silent_thread_stops_the_layout_in_time() {
    for silent in Watched::ALL {
        let result = check_silence(station, Cause::Silence(silent));
        assert_eq!(result, Ok(()), "{silent:?}");
    }
}

#[test]
fn a_silent_command_station_stops_the_whole_layout_in_time() {
    assert_eq!(check_silence(station, Cause::SilentPeer), Ok(()));
}

#[test]
fn a_command_station_that_answers_again_near_the_limit_leaves_no_half_of_a_stop() {
    assert_eq!(check_return(station), Ok(()));
}

#[test]
fn no_request_outlives_the_connection() {
    for interrupted in [Interrupted::Call, Interrupted::Frame] {
        let result = rig::reconnect(&station(), interrupted, Sabotage::None);
        assert_eq!(result, Ok(()), "{interrupted:?}");
    }
}

#[test]
fn a_request_that_outlives_the_connection_is_found() {
    let renewed = Sabotage::RenewedTickets;
    let in_call = rig::reconnect(&station(), Interrupted::Call, renewed);
    assert_eq!(in_call, Err(Failure::CommandAfterStop));
    let in_frame = rig::reconnect(&careless(), Interrupted::Frame, Sabotage::None);
    assert_eq!(in_frame, Err(Failure::CommandAfterStop));
}

#[test]
fn a_stop_arrives_beside_a_frame_that_stands_still() {
    for cause in [
        Cause::Shortcut,
        Cause::Control,
        Cause::StopKey,
        Cause::LostConnection,
    ] {
        let result = check_cause(station, Sabotage::None, (cause, Fault::StalledFrame));
        assert_eq!(result, Ok(()), "{cause:?}");
    }
}

#[test]
fn a_frame_that_outlives_the_stop_is_found() {
    let broken = (Cause::Shortcut, Fault::StalledFrame);
    let result = check_cause(careless, Sabotage::None, broken);
    assert_eq!(result, Err(Failure::CommandAfterStop));
}

#[test]
fn a_lock_in_the_path_is_found() {
    let result = check_cause(
        station,
        Sabotage::SharedLock,
        (Cause::Shortcut, Fault::HungRuntime),
    );
    assert_eq!(result, Err(Failure::Lost));
}

#[test]
fn a_shared_queue_in_the_path_is_found() {
    let result = check_cause(
        station,
        Sabotage::SharedQueue,
        (Cause::Shortcut, Fault::HungRuntime),
    );
    assert_eq!(result, Err(Failure::Lost));
}

#[test]
fn a_command_that_outlives_the_stop_is_found() {
    let result = check_cause(
        station,
        Sabotage::RenewedTickets,
        (Cause::Shortcut, Fault::HungRuntime),
    );
    assert_eq!(result, Err(Failure::CommandAfterRelease));
}

#[test]
fn the_control_on_the_screen_stops_the_layout_under_every_fault() {
    for fault in [
        Fault::BlockedWindows,
        Fault::HungRuntime,
        Fault::FullQueues,
        Fault::HighLoad,
        Fault::SlowPeer,
    ] {
        let result = check_cause(station, Sabotage::None, (Cause::Control, fault));
        assert_eq!(result, Ok(()), "{fault:?}");
    }
}

#[test]
fn whoever_agrees_to_quit_stops_the_layout() {
    for situation in [Situation::Running, Situation::Unknown] {
        for fault in [None, Some(Fault::HungRuntime), Some(Fault::HighLoad)] {
            let result = check_quit(station, Question::Confirm { situation, fault });
            assert_eq!(result, Ok(()), "{situation:?} {fault:?}");
        }
    }
}

#[test]
fn the_runtime_watchdog_stops_the_layout_while_the_quit_question_is_open() {
    let result = check_quit(station, Question::Unanswered);
    assert_eq!(result, Ok(()));
}

#[test]
fn whoever_does_not_agree_to_quit_leaves_the_layout_running() {
    let peers = [station(), station()];
    assert_eq!(rig::stay(peers.each_ref(), TrackPower::On), Ok(()));
}

#[test]
fn quitting_without_track_power_neither_asks_nor_stops_anything() {
    let peers = [station(), station()];
    assert_eq!(rig::stay(peers.each_ref(), TrackPower::Off), Ok(()));
}

#[test]
fn a_stop_that_nobody_pressed_in_the_program_arrives_under_every_fault() {
    for cause in [Cause::StopKey, Cause::LostConnection, Cause::SystemEnd] {
        for fault in [
            Fault::BlockedWindows,
            Fault::HungRuntime,
            Fault::FullQueues,
            Fault::HighLoad,
        ] {
            let result = check_cause(station, Sabotage::None, (cause, fault));
            assert_eq!(result, Ok(()), "{cause:?} {fault:?}");
        }
    }
}

#[test]
fn the_end_of_the_program_stops_the_layout() {
    for fault in [
        Fault::BlockedWindows,
        Fault::HungRuntime,
        Fault::HighLoad,
        Fault::SlowPeer,
    ] {
        let result = check_cause(station, Sabotage::None, (Cause::End, fault));
        assert_eq!(result, Ok(()), "{fault:?}");
    }
}
