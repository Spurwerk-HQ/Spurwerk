// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::thread;

use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::AlarmSink;
use spwk_hal::api::CONNECTION_LIMIT;
use spwk_hal::api::Confirmation;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::HEARTBEAT_LIMIT;
use spwk_hal::api::StopLane as _;
use spwk_hal::api::TrackPower;

use super::*;
use crate::backend_contract::Collector;
use crate::backend_contract::check_backend;
use crate::backend_contract::send;
use crate::fake_clock::FakeClock;
use crate::fake_peer::FakePeer;
use crate::no_messages::NoMessages;

#[derive(Debug)]
struct Alarms(Sender<Alarm>);

impl AlarmSink for Alarms {
    fn raise(&self, alarm: Alarm) {
        // The couriers may outlive the test.
        let _received = self.0.send(alarm);
    }
}

/// Connects to `station`, whose track power can be switched.
fn connect(station: &FakeStation, clock: &FakeClock) -> (FakeBackend, FakeLane, Receiver<Alarm>) {
    let (events, _heard) = mpsc::channel();
    let (alarms, raised) = mpsc::channel();
    let sinks = Sinks {
        events: Box::new(Collector(events)),
        alarms: Box::new(Alarms(alarms)),
        messages: Box::new(NoMessages),
    };
    let support = TrackPowerSupport::Switched;
    let clock = Box::new(clock.clone());
    let (backend, lane) = FakeBackend::connect(station.clone(), support, clock, sinks);
    (backend, lane, raised)
}
#[test]
fn keeps_the_contract_whatever_it_offers() {
    for support in [
        TrackPowerSupport::None,
        TrackPowerSupport::Reported,
        TrackPowerSupport::Switched,
    ] {
        for power in [TrackPower::Off, TrackPower::On] {
            let create = || FakePeer {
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
        let create = || FakePeer {
            station: FakeStation::new(TrackPower::On).with_watchdog(watchdog),
            support: TrackPowerSupport::Switched,
        };
        assert_eq!(check_backend(create), Ok(()), "{watchdog:?}");
    }
    for last_function in [0, 28, 68].map(|number| FunctionNumber::new(number).unwrap()) {
        let support = DrivingSupport::ByAddress { last_function };
        let create = || FakePeer {
            station: FakeStation::new(TrackPower::On).with_driving(support),
            support: TrackPowerSupport::Switched,
        };
        assert_eq!(check_backend(create), Ok(()), "{support:?}");
    }
}

#[test]
fn keeps_the_contract_with_accessories_and_detectors() {
    let create = || FakePeer {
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
    let (mut backend, mut lane, _raised) = connect(&station, &clock);
    clock.advance(HEARTBEAT_LIMIT);
    assert_eq!(station.track_power(), TrackPower::On);
    assert_eq!(
        send(&mut backend, Command::SwitchOnConnectionWatchdog),
        Ok(())
    );
    clock.advance(HEARTBEAT_LIMIT / 2);
    assert_eq!(lane.write_heartbeat(), Ok(()));
    station.settle();
    clock.advance(HEARTBEAT_LIMIT / 2);
    assert_eq!(station.track_power(), TrackPower::On);
    clock.advance(HEARTBEAT_LIMIT / 2);
    assert_eq!(station.track_power(), TrackPower::Off);
}

/// Nobody looks at the command station between the end of its time and the next heartbeat.
#[test]
fn a_heartbeat_that_comes_too_late_does_not_hide_the_silence_before_it() {
    let clock = FakeClock::default();
    let station = FakeStation::new(TrackPower::On).with_watchdog(ConnectionWatchdog::WithHeartbeat);
    let (mut backend, mut lane, _raised) = connect(&station, &clock);
    let switched = send(&mut backend, Command::SwitchOnConnectionWatchdog);
    assert_eq!(switched, Ok(()));
    let held = station.lock();
    clock.advance(HEARTBEAT_LIMIT);
    assert_eq!(lane.write_heartbeat(), Ok(()));
    drop(held);
    assert_eq!(station.track_power(), TrackPower::Off);
}

/// Nobody looks at the command station between the end of its time and its answer.
#[test]
fn an_answer_that_comes_too_late_does_not_hide_the_loss() {
    let clock = FakeClock::default();
    let station = FakeStation::new(TrackPower::On);
    let (_backend, _lane, raised) = connect(&station, &clock);
    {
        let mut state = station.lock();
        state.answers = Answers::Never;
        clock.advance(CONNECTION_LIMIT);
        state.answers = Answers::AtOnce;
        state.poll();
    }
    station.settle();
    let alarms: Vec<_> = raised.try_iter().map(|alarm| alarm.kind).collect();
    let lost = AlarmKind::ConnectionLost { track_power: None };
    assert_eq!(alarms, [lost, AlarmKind::ConnectionReturned]);
}

/// The backend cannot see the track, only what the command station said of it.
#[test]
fn a_loss_tells_the_power_that_was_reported_and_not_the_one_on_the_track() {
    let clock = FakeClock::default();
    let station = FakeStation::new(TrackPower::On);
    let (mut backend, _lane, raised) = connect(&station, &clock);
    let lose = || {
        station.cut();
        station.restore();
        station.settle();
        let alarms: Vec<_> = raised.try_iter().map(|alarm| alarm.kind).collect();
        alarms.first().copied()
    };
    let with_power = |track_power| Some(AlarmKind::ConnectionLost { track_power });
    assert_eq!(lose(), with_power(None));
    station.switch_by_hand(TrackPower::Off);
    station.lock().track_power = TrackPower::On;
    assert_eq!(lose(), with_power(Some(TrackPower::Off)));
    assert_eq!(lose(), with_power(None), "what was known is forgotten");
    assert_eq!(send(&mut backend, Command::ReportState), Ok(()));
    assert_eq!(lose(), with_power(Some(TrackPower::On)));
}

#[test]
fn the_lane_writes_while_the_queue_holds_the_command_station() {
    let clock = FakeClock::default();
    let station = FakeStation::new(TrackPower::On);
    let (_backend, mut lane, _raised) = connect(&station, &clock);
    thread::scope(|scope| {
        let held = station.lock();
        let writer = scope.spawn(move || {
            lane.hold();
            assert_eq!(lane.write_stop(), Ok(()));
            assert_eq!(lane.confirmation(), Confirmation::Missing);
            lane
        });
        // It would never end if it waited for the command station.
        let lane = writer.join().unwrap();
        clock.advance(HEARTBEAT_LIMIT);
        let taken_at = clock.now();
        assert_eq!(held.track_power, TrackPower::On);
        drop(held);
        // It counts from when the command station took it in, not from when it was sent.
        assert_eq!(station.stops(), [taken_at]);
        assert_eq!(station.track_power(), TrackPower::Off);
        assert_eq!(lane.confirmation(), Confirmation::Received);
    });
}
