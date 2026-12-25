// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::Functions;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Sinks;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::TurnoutPosition;
use spwk_shared_kernel::api::Clock;
use spwk_testkit::api::Answers;
use spwk_testkit::api::FakeBackend;
use spwk_testkit::api::FakeLane;
use spwk_testkit::api::FakeStation;

use super::*;

/// The command station in memory.
struct FakePeer(FakeStation);

impl BackendFixture for FakePeer {
    type Backend = FakeBackend;
    type Lane = FakeLane;

    fn connect(&self, sinks: Sinks, clock: Box<dyn Clock>) -> (FakeBackend, FakeLane) {
        FakeBackend::connect(self.0.clone(), TrackPowerSupport::Switched, clock, sinks)
    }

    fn track_power(&self) -> TrackPower {
        self.0.track_power()
    }

    fn frames(&self) -> Vec<PeerFrame> {
        self.0.frames()
    }

    fn stops(&self) -> Vec<Timestamp> {
        self.0.stops()
    }

    fn switch_by_hand(&self, power: TrackPower) {
        self.0.switch_by_hand(power);
    }

    fn set_queue(&self, queue: QueueFlow) {
        self.0.set_queue(queue);
    }

    fn motion(&self, address: LocomotiveAddress) -> Motion {
        self.0.motion(address)
    }

    fn functions(&self, address: LocomotiveAddress) -> Functions {
        self.0.functions(address)
    }

    fn drive_by_hand(&self, address: LocomotiveAddress, motion: Motion) {
        self.0.drive_by_hand(address, motion);
    }

    fn position(&self, address: AccessoryAddress) -> Option<TurnoutPosition> {
        self.0.position(address)
    }

    fn set_accessory_by_hand(&self, address: AccessoryAddress, position: TurnoutPosition) {
        self.0.set_accessory_by_hand(address, position);
    }

    fn occupy(&self, input: FeedbackInput, occupancy: Occupancy) {
        self.0.occupy(input, occupancy);
    }

    fn hang(&self) {
        self.0.set_answers(Answers::Never);
    }

    fn press_stop_key(&self) {
        self.0.press_stop_key();
    }

    fn cut(&self) {
        self.0.cut();
    }

    fn restore(&self) {
        self.0.restore();
    }
}

fn station() -> FakePeer {
    FakePeer(FakeStation::new(TrackPower::On))
}

/// The connection as the program makes it.
fn as_it_is(backend: WiredBackend) -> WiredBackend {
    backend
}

#[test]
fn a_stop_arrives_while_the_windows_are_blocked() {
    let result = check_cause(station, &as_it_is, (Cause::Shortcut, Fault::BlockedWindows));
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_while_the_runtime_hangs() {
    let result = check_cause(station, &as_it_is, (Cause::Shortcut, Fault::HungRuntime));
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_while_every_queue_is_full() {
    let result = check_cause(station, &as_it_is, (Cause::Shortcut, Fault::FullQueues));
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_under_high_load() {
    let result = check_cause(station, &as_it_is, (Cause::Shortcut, Fault::HighLoad));
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_at_a_slow_command_station() {
    let result = check_cause(station, &as_it_is, (Cause::Shortcut, Fault::SlowPeer));
    assert_eq!(result, Ok(()));
}

#[test]
fn a_silent_thread_stops_the_layout_in_time() {
    for silent in Watched::ALL {
        let result = check_silence(station, &as_it_is, silent);
        assert_eq!(result, Ok(()), "{silent:?}");
    }
}

#[test]
fn a_lock_in_the_path_is_found() {
    let result = check_cause(
        station,
        &sabotage::share_a_lock,
        (Cause::Shortcut, Fault::HungRuntime),
    );
    assert_eq!(result, Err(Failure::Lost));
}

#[test]
fn a_shared_queue_in_the_path_is_found() {
    let result = check_cause(
        station,
        &sabotage::share_the_queue,
        (Cause::Shortcut, Fault::HungRuntime),
    );
    assert_eq!(result, Err(Failure::Lost));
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
            let result = check_cause(station, &as_it_is, (cause, fault));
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
        let result = check_cause(station, &as_it_is, (Cause::End, fault));
        assert_eq!(result, Ok(()), "{fault:?}");
    }
}
