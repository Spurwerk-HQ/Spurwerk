// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every hardware backend tells the emergency stop (ADR-0011 rule 11, ADR-0032).

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::AlarmSink;
use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Event;
use spwk_hal::api::LinkState;
use spwk_hal::api::Report;
use spwk_hal::api::Sinks;
use spwk_hal::api::StopLane;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;

use crate::backend_contract::BackendFixture;
use crate::backend_contract::Collector;
use crate::backend_contract::take_connection;
use crate::backend_contract::wait_until;
use crate::contract::Violation;
use crate::contract::expect;
use crate::fake_backend::PeerFrame;
use crate::fake_clock::FakeClock;
use crate::no_messages::NoMessages;

#[derive(Debug)]
struct AlarmCollector(Sender<Alarm>);

impl AlarmSink for AlarmCollector {
    fn raise(&self, alarm: Alarm) {
        // A backend may raise an alarm after the suite is done with it.
        let _received = self.0.send(alarm);
    }
}

/// A backend with everything that it tells.
struct Connected<F: BackendFixture> {
    fixture: F,
    backend: F::Backend,
    lane: F::Lane,
    events: Receiver<Event>,
    alarms: Receiver<Alarm>,
}

impl<F: BackendFixture> Connected<F> {
    fn new(fixture: F) -> Self {
        let (event_sink, events) = mpsc::channel();
        let (alarm_sink, alarms) = mpsc::channel();
        let sinks = Sinks {
            events: Box::new(Collector(event_sink)),
            alarms: Box::new(AlarmCollector(alarm_sink)),
            messages: Box::new(NoMessages),
        };
        let (backend, lane) = fixture.connect(sinks, Box::new(FakeClock::default()));
        Self {
            fixture,
            backend,
            lane,
            events,
            alarms,
        }
    }

    fn raises(&self, kind: AlarmKind) -> bool {
        wait_until(|| self.alarms.try_iter().any(|alarm| alarm.kind == kind))
    }

    fn reports(&self, report: Report) -> bool {
        wait_until(|| self.events.try_iter().any(|event| event.report == report))
    }
}

/// Checks the rules of the alarms, each with a new peer from `create`.
pub(crate) fn check_alarms<F: BackendFixture>(create: impl Fn() -> F) -> Result<(), Violation> {
    check_own_stop(Connected::new(create()))?;
    check_stop_key(&Connected::new(create()))?;
    check_lost_connection(Connected::new(create()))
}

/// The peer confirms a stop of the program, and that triggers nothing new.
fn check_own_stop<F: BackendFixture>(mut one: Connected<F>) -> Result<(), Violation> {
    take_connection(&mut one.lane)?;
    expect("the lane writes the stop", &one.lane.write_stop(), &Ok(()))?;
    let is_told = one.reports(Report::Stopped);
    expect("a stop in effect is reported", &is_told, &true)?;
    let alarm = one.alarms.try_recv().ok();
    expect("the program's own stop is no alarm", &alarm, &None)
}

fn check_stop_key<F: BackendFixture>(one: &Connected<F>) -> Result<(), Violation> {
    one.fixture.press_stop_key();
    let is_raised = one.raises(AlarmKind::StopHeld);
    expect("a stop at the peer is an alarm", &is_raised, &true)
}

/// A lost connection is an alarm with the last known power, and nothing starts on its return.
fn check_lost_connection<F: BackendFixture>(mut one: Connected<F>) -> Result<(), Violation> {
    let support = one.backend.capabilities().track_power;
    let is_known = support != TrackPowerSupport::None;
    let track_power = is_known.then_some(one.fixture.track_power());
    let asked = one.backend.send(Command::ReportState);
    expect("the state can be asked for", &asked, &Ok(()))?;
    if let Some(power) = track_power {
        let is_reported = one.reports(Report::TrackPower(power));
        expect("the state is reported when asked for", &is_reported, &true)?;
    }
    one.fixture.cut();
    let is_raised = one.raises(AlarmKind::ConnectionLost { track_power });
    expect("a lost connection is an alarm", &is_raised, &true)?;
    let is_told = one.reports(Report::Link(LinkState::Lost));
    expect("a lost connection is reported", &is_told, &true)?;

    let before = one.fixture.frames().len();
    // It may be taken or refused, but it must not wait for the connection.
    let on = Command::SwitchTrackPower(TrackPower::On);
    let _is_taken = one.backend.send(on).is_ok();
    one.fixture.restore();
    let is_raised = one.raises(AlarmKind::ConnectionReturned);
    expect("the return is told to the stop", &is_raised, &true)?;
    let is_told = one.reports(Report::Link(LinkState::Up));
    expect("the return is reported", &is_told, &true)?;
    let asked = one.backend.send(Command::ReportState);
    expect("the connection can be used again", &asked, &Ok(()))?;
    let frames = || one.fixture.frames().split_off(before);
    let is_through = wait_until(|| frames().contains(&PeerFrame::Command(Command::ReportState)));
    expect("the connection can be used again", &is_through, &true)?;
    let has_started = frames().contains(&PeerFrame::Command(on));
    expect("nothing starts on the return", &has_started, &false)
}
