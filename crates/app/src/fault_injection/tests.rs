// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_hal::api::EventSink;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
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

    fn connect(
        &self,
        events: Box<dyn EventSink>,
        clock: Box<dyn Clock>,
    ) -> (FakeBackend, FakeLane) {
        FakeBackend::connect(self.0.clone(), TrackPowerSupport::Switched, clock, events)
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

    fn hang(&self) {
        self.0.set_answers(Answers::Never);
    }
}

fn station() -> FakePeer {
    FakePeer(FakeStation::new(TrackPower::On))
}

/// The connection as the program makes it.
fn as_it_is(connection: WiredConnection) -> WiredConnection {
    connection
}

#[test]
fn a_stop_arrives_while_the_windows_are_blocked() {
    let result = check_input(station, &as_it_is, Fault::BlockedWindows);
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_while_the_runtime_hangs() {
    let result = check_input(station, &as_it_is, Fault::HungRuntime);
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_while_every_queue_is_full() {
    let result = check_input(station, &as_it_is, Fault::FullQueues);
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_under_high_load() {
    let result = check_input(station, &as_it_is, Fault::HighLoad);
    assert_eq!(result, Ok(()));
}

#[test]
fn a_stop_arrives_at_a_slow_command_station() {
    let result = check_input(station, &as_it_is, Fault::SlowPeer);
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
    let result = check_input(station, &sabotage::share_a_lock, Fault::HungRuntime);
    assert_eq!(result, Err(Failure::Lost));
}

#[test]
fn a_shared_queue_in_the_path_is_found() {
    let result = check_input(station, &sabotage::share_the_queue, Fault::HungRuntime);
    assert_eq!(result, Err(Failure::Lost));
}
