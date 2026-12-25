// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_testkit::api::FakePeer;
use spwk_testkit::api::FakeStation;

use super::*;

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
        let result = check_silence(station, silent);
        assert_eq!(result, Ok(()), "{silent:?}");
    }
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
fn quitting_stops_a_layout_that_nobody_knows_anything_about() {
    for fault in [Fault::BlockedWindows, Fault::HungRuntime, Fault::HighLoad] {
        let result = check_cause(station, Sabotage::None, (Cause::Quit, fault));
        assert_eq!(result, Ok(()), "{fault:?}");
    }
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
