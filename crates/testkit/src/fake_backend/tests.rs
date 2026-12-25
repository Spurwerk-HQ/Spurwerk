// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::Functions;
use spwk_hal::api::HEARTBEAT_LIMIT;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::Occupancy;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TurnoutPosition;

use super::*;
use crate::backend_contract::BackendFixture;
use crate::backend_contract::check_backend;
use crate::backend_contract::send;
use crate::fake_clock::FakeClock;
use crate::no_alarms::NoAlarms;
use crate::no_messages::NoMessages;

struct Fixture {
    station: FakeStation,
    support: TrackPowerSupport,
}

impl BackendFixture for Fixture {
    type Backend = FakeBackend;
    type Lane = FakeLane;

    fn connect(&self, sinks: Sinks, clock: Box<dyn Clock>) -> (FakeBackend, FakeLane) {
        FakeBackend::connect(self.station.clone(), self.support, clock, sinks)
    }

    fn track_power(&self) -> TrackPower {
        self.station.track_power()
    }

    fn motion(&self, address: LocomotiveAddress) -> Motion {
        self.station.motion(address)
    }

    fn functions(&self, address: LocomotiveAddress) -> Functions {
        self.station.functions(address)
    }

    fn drive_by_hand(&self, address: LocomotiveAddress, motion: Motion) {
        self.station.drive_by_hand(address, motion);
    }

    fn position(&self, address: AccessoryAddress) -> Option<TurnoutPosition> {
        self.station.position(address)
    }

    fn set_accessory_by_hand(&self, address: AccessoryAddress, position: TurnoutPosition) {
        self.station.set_accessory_by_hand(address, position);
    }

    fn occupy(&self, input: FeedbackInput, occupancy: Occupancy) {
        self.station.occupy(input, occupancy);
    }

    fn frames(&self) -> Vec<PeerFrame> {
        self.station.frames()
    }

    fn stops(&self) -> Vec<Timestamp> {
        self.station.stops()
    }

    fn switch_by_hand(&self, power: TrackPower) {
        self.station.switch_by_hand(power);
    }

    fn set_queue(&self, queue: QueueFlow) {
        self.station.set_queue(queue);
    }

    fn hang(&self) {
        self.station.set_answers(Answers::Never);
    }

    fn press_stop_key(&self) {
        self.station.press_stop_key();
    }

    fn cut(&self) {
        self.station.cut();
    }

    fn restore(&self) {
        self.station.restore();
    }
}

#[test]
fn keeps_the_contract_whatever_it_offers() {
    for support in [
        TrackPowerSupport::None,
        TrackPowerSupport::Reported,
        TrackPowerSupport::Switched,
    ] {
        for power in [TrackPower::Off, TrackPower::On] {
            let create = || Fixture {
                station: FakeStation::new(power),
                support,
            };
            assert_eq!(check_backend(create), Ok(()), "{support:?} {power:?}");
        }
    }
    for watchdog in [
        ConnectionWatchdog::OfTheStation,
        ConnectionWatchdog::WithHeartbeat,
    ] {
        let create = || Fixture {
            station: FakeStation::new(TrackPower::On).with_watchdog(watchdog),
            support: TrackPowerSupport::Switched,
        };
        assert_eq!(check_backend(create), Ok(()), "{watchdog:?}");
    }
    for last_function in [0, 28, 68].map(|number| FunctionNumber::new(number).unwrap()) {
        let support = DrivingSupport::ByAddress { last_function };
        let create = || Fixture {
            station: FakeStation::new(TrackPower::On).with_driving(support),
            support: TrackPowerSupport::Switched,
        };
        assert_eq!(check_backend(create), Ok(()), "{support:?}");
    }
}

#[test]
fn keeps_the_contract_with_accessories_and_detectors() {
    let create = || Fixture {
        station: FakeStation::new(TrackPower::On)
            .with_accessories()
            .with_feedback(FeedbackSupport::Modules {
                modules: 10,
                contacts: 8,
            }),
        support: TrackPowerSupport::Switched,
    };
    assert_eq!(check_backend(create), Ok(()));
}

#[test]
fn a_station_that_waits_for_heartbeats_stops_without_them() {
    let clock = FakeClock::default();
    let station = FakeStation::new(TrackPower::On).with_watchdog(ConnectionWatchdog::WithHeartbeat);
    let (events, _heard) = std::sync::mpsc::channel();
    let sinks = Sinks {
        events: Box::new(Sink(events)),
        alarms: Box::new(NoAlarms),
        messages: Box::new(NoMessages),
    };
    let support = TrackPowerSupport::Switched;
    let (mut backend, mut lane) =
        FakeBackend::connect(station.clone(), support, Box::new(clock.clone()), sinks);
    clock.advance(HEARTBEAT_LIMIT);
    assert_eq!(station.track_power(), TrackPower::On);
    assert_eq!(
        send(&mut backend, Command::SwitchOnConnectionWatchdog),
        Ok(())
    );
    clock.advance(HEARTBEAT_LIMIT / 2);
    assert_eq!(lane.write_heartbeat(), Ok(()));
    clock.advance(HEARTBEAT_LIMIT / 2);
    assert_eq!(station.track_power(), TrackPower::On);
    clock.advance(HEARTBEAT_LIMIT / 2);
    assert_eq!(station.track_power(), TrackPower::Off);
}

#[derive(Debug)]
struct Sink(std::sync::mpsc::Sender<Event>);

impl EventSink for Sink {
    fn report(&self, event: Event) {
        let _received = self.0.send(event);
    }
}
