// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every hardware backend keeps (ADR-0003).

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::time::Duration;
use std::time::Instant;

use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;

use crate::contract::Violation;
use crate::contract::expect;

/// How long a peer in a test may take to answer.
const ANSWER_LIMIT: Duration = Duration::from_secs(2);

/// How many commands the suite sends to a peer that hangs.
const FLOOD: usize = 10_000;

/// A peer in a test, to which the suite connects the backend.
pub trait BackendFixture {
    /// The backend.
    type Backend: Backend;

    /// Connects a new backend to the peer; its events go to `events`.
    fn connect(&self, events: Box<dyn EventSink>) -> Self::Backend;

    /// The power that the track of the peer has.
    fn track_power(&self) -> TrackPower;

    /// Switches the track power at the peer itself, as its own button does.
    fn switch_by_hand(&self, backend: &Self::Backend, power: TrackPower);

    /// Lets the peer take in nothing more and answer nothing.
    fn hang(&self);
}

#[derive(Debug)]
struct Collector(Sender<Event>);

impl EventSink for Collector {
    fn report(&self, event: Event) {
        // A backend may report after the suite is done with it.
        let _received = self.0.send(event);
    }
}

/// Checks the rules of the hardware port, each with a new peer from `create`.
///
/// # Errors
///
/// Returns the first rule that the backend breaks.
pub fn check_backend<F: BackendFixture>(create: impl Fn() -> F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let fixture = create();
    let before = fixture.track_power();
    let mut backend = fixture.connect(Box::new(Collector(events)));
    let support = backend.capabilities().track_power;
    expect(
        "connecting leaves the track power alone",
        &fixture.track_power(),
        &before,
    )?;
    if support == TrackPowerSupport::None {
        expect_no_switching(&mut backend)?;
    } else {
        check_reports(&fixture, &mut backend, &heard)?;
    }
    expect(
        "the capabilities stay the same",
        &backend.capabilities().track_power,
        &support,
    )?;
    check_hanging_peer(&create())
}

fn check_reports<F: BackendFixture>(
    fixture: &F,
    backend: &mut F::Backend,
    heard: &Receiver<Event>,
) -> Result<(), Violation> {
    expect(
        "the state can be asked for",
        &backend.send(Command::ReportState),
        &Ok(()),
    )?;
    let present = fixture.track_power();
    expect_report("the state is reported when asked for", heard, present)?;
    for power in [TrackPower::On, TrackPower::Off] {
        fixture.switch_by_hand(backend, power);
        expect_report("a change at the peer is reported", heard, power)?;
    }
    if backend.capabilities().track_power != TrackPowerSupport::Switched {
        return expect_no_switching(backend);
    }
    for power in [TrackPower::On, TrackPower::Off] {
        let sent = backend.send(Command::SwitchTrackPower(power));
        expect("the track power can be switched", &sent, &Ok(()))?;
        expect_report("a switch is reported", heard, power)?;
        expect(
            "a switch is reported only once it is done",
            &fixture.track_power(),
            &power,
        )?;
    }
    Ok(())
}

fn expect_no_switching(backend: &mut impl Backend) -> Result<(), Violation> {
    expect(
        "what is not offered is refused",
        &backend.send(Command::SwitchTrackPower(TrackPower::On)),
        &Err(Refusal::Unsupported),
    )
}

/// Waits until the peer reports `power`; older reports may come first.
fn expect_report(
    rule: &'static str,
    heard: &Receiver<Event>,
    power: TrackPower,
) -> Result<(), Violation> {
    let end = Instant::now() + ANSWER_LIMIT;
    let mut last = None;
    while last != Some(Report::TrackPower(power)) {
        let left = end.saturating_duration_since(Instant::now());
        match heard.recv_timeout(left) {
            Ok(event) => last = Some(event.report),
            Err(_ended) => break,
        }
    }
    expect(rule, &last, &Some(Report::TrackPower(power)))
}

/// A peer that hangs neither makes the backend wait nor counts as an answer.
fn check_hanging_peer<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let mut backend = fixture.connect(Box::new(Collector(events)));
    if backend.capabilities().track_power != TrackPowerSupport::Switched {
        return Ok(());
    }
    fixture.hang();
    while heard.try_recv().is_ok() {}
    let start = Instant::now();
    for _ in 0..FLOOD {
        let sent = backend.send(Command::SwitchTrackPower(TrackPower::On));
        let is_answer = matches!(sent, Ok(()) | Err(Refusal::Full));
        expect(
            "a hanging peer leaves the queue in order",
            &is_answer,
            &true,
        )?;
    }
    let is_quick = start.elapsed() < ANSWER_LIMIT;
    expect("no command waits for the peer", &is_quick, &true)?;
    let answered = heard.try_recv().is_ok();
    expect("only the peer confirms a command", &answered, &false)
}
