// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every hardware backend tells the emergency stop (ADR-0011 rule 11, ADR-0032).

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::time::Instant;

use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::AlarmSink;
use spwk_hal::api::Backend;
use spwk_hal::api::CONNECTION_LIMIT;
use spwk_hal::api::Command;
use spwk_hal::api::Confirmation;
use spwk_hal::api::Event;
use spwk_hal::api::LinkState;
use spwk_hal::api::Message;
use spwk_hal::api::MessageSink;
use spwk_hal::api::Report;
use spwk_hal::api::Sinks;
use spwk_hal::api::StopLane;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_shared_kernel::api::Clock as _;

use crate::backend_contract::ANSWER_LIMIT;
use crate::backend_contract::BackendFixture;
use crate::backend_contract::Collector;
use crate::backend_contract::send;
use crate::backend_contract::wait_until;
use crate::contract::Violation;
use crate::contract::expect;
use crate::fake_backend::PeerFrame;
use crate::fake_backend::QueueFlow;
use crate::fake_clock::FakeClock;
use crate::no_messages::NoMessages;
use crate::stop_contract::take_connection;

/// How many times the suite lets half the limit pass while the peer has nothing to say.
const QUIET_STEPS: usize = 4;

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
    clock: FakeClock,
}

/// Takes every message and returns only once it may, as if the protocol monitor hung.
#[derive(Debug)]
struct HangingMessages(Receiver<()>);

impl MessageSink for HangingMessages {
    fn note(&self, _message: Message<'_>) {
        // It ends when the other end goes.
        let _is_over = self.0.recv().is_err();
    }
}

impl<F: BackendFixture> Connected<F> {
    fn new(fixture: F) -> Self {
        Self::with_messages(fixture, Box::new(NoMessages))
    }

    fn with_messages(fixture: F, messages: Box<dyn MessageSink>) -> Self {
        let (event_sink, events) = mpsc::channel();
        let (alarm_sink, alarms) = mpsc::channel();
        let sinks = Sinks {
            events: Box::new(Collector(event_sink)),
            alarms: Box::new(AlarmCollector(alarm_sink)),
            messages,
        };
        let clock = FakeClock::default();
        let (backend, lane) = fixture.connect(sinks, Box::new(clock.clone()));
        Self {
            fixture,
            backend,
            lane,
            events,
            alarms,
            clock,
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
    check_lost_connection(Connected::new(create()))?;
    check_unknown_power(&Connected::new(create()))?;
    check_silence(Connected::new(create()))?;
    check_late_answer(&Connected::new(create()))?;
    check_undone_stop(Connected::new(create()))?;
    check_hanging_monitor(create())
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
    let asked = send(&mut one.backend, Command::ReportState);
    expect("the state can be asked for", &asked, &Ok(()))?;
    if let Some(power) = track_power {
        let is_reported = one.reports(Report::TrackPower(power));
        expect("the state is reported when asked for", &is_reported, &true)?;
    }
    let on = Command::SwitchTrackPower(TrackPower::On);
    one.fixture.set_queue(QueueFlow::Blocked);
    // It may be refused as something that the backend does not offer.
    let _is_waiting = send(&mut one.backend, on).is_ok();
    let before = one.fixture.frames().len();
    one.fixture.cut();
    let is_raised = one.raises(AlarmKind::ConnectionLost { track_power });
    expect("a lost connection is an alarm", &is_raised, &true)?;
    let is_told = one.reports(Report::Link(LinkState::Lost));
    expect("a lost connection is reported", &is_told, &true)?;

    let asked = send(&mut one.backend, Command::ReportState);
    expect("the state can be asked for", &asked, &Ok(()))?;
    let is_told = one.reports(Report::Link(LinkState::Lost));
    expect("the state tells of a lost connection", &is_told, &true)?;
    // It may be taken or refused, but it must not wait for the connection.
    let _is_taken = send(&mut one.backend, on).is_ok();
    one.fixture.set_queue(QueueFlow::Free);
    one.fixture.restore();
    let is_raised = one.raises(AlarmKind::ConnectionReturned);
    expect("the return is told to the stop", &is_raised, &true)?;
    let is_told = one.reports(Report::Link(LinkState::Up));
    expect("the return is reported", &is_told, &true)?;
    let asked = send(&mut one.backend, Command::ReportState);
    expect("the connection can be used again", &asked, &Ok(()))?;
    let frames = || one.fixture.frames().split_off(before);
    let is_through = wait_until(|| frames().contains(&PeerFrame::Command(Command::ReportState)));
    expect("the connection can be used again", &is_through, &true)?;
    let has_started = frames().contains(&PeerFrame::Command(on));
    expect("nothing starts on the return", &has_started, &false)
}

/// A connection that is lost before the peer said anything about its power tells that nobody knows
/// it.
fn check_unknown_power<F: BackendFixture>(one: &Connected<F>) -> Result<(), Violation> {
    one.fixture.cut();
    let mut reports = Vec::new();
    let is_told = wait_until(|| {
        reports.extend(one.events.try_iter().map(|event| event.report));
        reports.contains(&Report::Link(LinkState::Lost))
    });
    expect("a lost connection is reported", &is_told, &true)?;
    let power = |report: &Report| {
        if let Report::TrackPower(power) = report {
            Some(*power)
        } else {
            None
        }
    };
    let track_power = reports.iter().rev().find_map(power);
    let is_raised = one.raises(AlarmKind::ConnectionLost { track_power });
    expect(
        "a lost connection tells the power that was reported last",
        &is_raised,
        &true,
    )
}

/// An answer after the limit does not hide that the connection was lost.
fn check_late_answer<F: BackendFixture>(one: &Connected<F>) -> Result<(), Violation> {
    one.fixture.hang();
    one.clock.advance(CONNECTION_LIMIT);
    one.fixture.restore();
    let mut alarms = Vec::new();
    let is_over = wait_until(|| {
        alarms.extend(one.alarms.try_iter().map(|alarm| alarm.kind));
        alarms.contains(&AlarmKind::ConnectionReturned)
    });
    expect("a peer that answers late returns", &is_over, &true)?;
    let is_loss = |kind: &AlarmKind| matches!(kind, AlarmKind::ConnectionLost { .. });
    expect(
        "a peer that answers late was lost before",
        &alarms.first().is_some_and(is_loss),
        &true,
    )
}

/// A peer that reports power again after it confirmed the stop has not stopped.
fn check_undone_stop<F: BackendFixture>(mut one: Connected<F>) -> Result<(), Violation> {
    if one.backend.capabilities().track_power == TrackPowerSupport::None {
        return Ok(());
    }
    take_connection(&mut one.lane)?;
    expect("the lane writes the stop", &one.lane.write_stop(), &Ok(()))?;
    let is_confirmed = wait_until(|| one.lane.confirmation() == Confirmation::Received);
    expect("the peer confirms the stop", &is_confirmed, &true)?;
    one.fixture.switch_by_hand(TrackPower::On);
    let is_raised = one.raises(AlarmKind::StopUndone);
    expect("a stop that the peer undid is an alarm", &is_raised, &true)?;
    expect(
        "a stop that the peer undid is not confirmed",
        &one.lane.confirmation(),
        &Confirmation::Missing,
    )?;
    take_connection(&mut one.lane)?;
    expect("the lane writes the stop", &one.lane.write_stop(), &Ok(()))?;
    let is_confirmed = wait_until(|| one.lane.confirmation() == Confirmation::Received);
    expect("the peer confirms the next stop", &is_confirmed, &true)?;
    expect(
        "the next stop ends the track power",
        &one.fixture.track_power(),
        &TrackPower::Off,
    )
}

/// A peer that says nothing for the limit counts as lost, although nobody cut the connection, and
/// one that has nothing to say does not.
fn check_silence<F: BackendFixture>(mut one: Connected<F>) -> Result<(), Violation> {
    let is_lost = |kind| matches!(kind, AlarmKind::ConnectionLost { .. });
    for _ in 0..QUIET_STEPS {
        one.clock.advance(CONNECTION_LIMIT / 2);
        let now = one.clock.now();
        let has_answered = wait_until(|| one.lane.heard_at() == now);
        expect("a quiet peer is asked for a sign", &has_answered, &true)?;
    }
    let is_raised = one.alarms.try_iter().any(|alarm| is_lost(alarm.kind));
    expect("a quiet peer does not count as lost", &is_raised, &false)?;

    one.fixture.hang();
    // The backend may refuse it once it is full.
    let _is_taken = send(&mut one.backend, Command::ReportState).is_ok();
    let heard_at = one.lane.heard_at();
    one.clock.advance(CONNECTION_LIMIT);
    let is_raised = wait_until(|| one.alarms.try_iter().any(|alarm| is_lost(alarm.kind)));
    expect("a silent peer counts as lost", &is_raised, &true)?;
    let is_told = one.reports(Report::Link(LinkState::Lost));
    expect("a silent peer is reported", &is_told, &true)?;
    expect(
        "only an answer is a sign of the peer",
        &one.lane.heard_at(),
        &heard_at,
    )
}

/// A sink that does not return holds up neither the priority lane nor the alarms (R-SAFE-9).
fn check_hanging_monitor<F: BackendFixture>(fixture: F) -> Result<(), Violation> {
    let (_end, hanging) = mpsc::channel();
    let mut one = Connected::with_messages(fixture, Box::new(HangingMessages(hanging)));
    let start = Instant::now();
    let asked = send(&mut one.backend, Command::ReportState);
    expect("the state can be asked for", &asked, &Ok(()))?;
    take_connection(&mut one.lane)?;
    expect("the lane writes the stop", &one.lane.write_stop(), &Ok(()))?;
    let is_quick = start.elapsed() < ANSWER_LIMIT;
    expect("no sink holds up the lane", &is_quick, &true)?;
    let is_confirmed = wait_until(|| one.lane.confirmation() == Confirmation::Received);
    expect("no sink holds up a confirmation", &is_confirmed, &true)?;
    check_stop_key(&one)
}
