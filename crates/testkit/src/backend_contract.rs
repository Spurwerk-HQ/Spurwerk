// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every hardware backend keeps (ADR-0003).

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::CommandNumber;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::Event;
use spwk_hal::api::EventSink;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::Functions;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::Sinks;
use spwk_hal::api::StopLane;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::TurnoutPosition;
use spwk_hal::api::WatchdogState;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;

use crate::alarm_contract::check_alarms;
use crate::contract::Violation;
use crate::contract::expect;
use crate::driving_contract::check_driving;
use crate::fake_backend::PeerFrame;
use crate::fake_backend::QueueFlow;
use crate::fake_clock::FakeClock;
use crate::message_contract::check_messages;
use crate::no_alarms::NoAlarms;
use crate::no_messages::NoMessages;
use crate::order_contract::check_order;
use crate::stop_contract::check_stops;
use crate::track_contract::check_accessories;
use crate::track_contract::check_feedback;

/// How long a peer in a test may take to answer.
pub(crate) const ANSWER_LIMIT: Duration = Duration::from_secs(2);

/// How often the suite looks for an answer.
const POLL: Duration = Duration::from_millis(1);

/// How many commands the suite sends to a peer that hangs.
pub(crate) const FLOOD: usize = 10_000;

/// A peer in a test, to which the suite connects the backend.
pub trait BackendFixture {
    /// The backend.
    type Backend: Backend;

    /// Its priority lane.
    type Lane: StopLane;

    /// Connects a new backend to the peer; its events and alarms go to `sinks`, with the time of
    /// `clock`.
    fn connect(&self, sinks: Sinks, clock: Box<dyn Clock>) -> (Self::Backend, Self::Lane);

    /// The power that the track of the peer has.
    fn track_power(&self) -> TrackPower;

    /// When the power of the track of the peer last changed, by the clock that the backend got, or
    /// `None` while it has not.
    fn power_changed_at(&self) -> Option<Timestamp>;

    /// How the locomotive at `address` moves.
    fn motion(&self, address: LocomotiveAddress) -> Motion;

    /// The functions of the locomotive at `address`.
    fn functions(&self, address: LocomotiveAddress) -> Functions;

    /// Drives a locomotive at the peer itself, as a handheld throttle does.
    fn drive_by_hand(&self, address: LocomotiveAddress, motion: Motion);

    /// How the accessory at `address` is set, or `None` when the peer does not know it.
    fn position(&self, address: AccessoryAddress) -> Option<TurnoutPosition>;

    /// Sets an accessory at the peer itself.
    fn set_accessory_by_hand(&self, address: AccessoryAddress, position: TurnoutPosition);

    /// Lets a detector of the peer tell this.
    fn occupy(&self, input: FeedbackInput, occupancy: Occupancy);

    /// Everything that reached the peer, in its order.
    fn frames(&self) -> Vec<PeerFrame>;

    /// When the peer took in the stop of every locomotive, each time by the clock that the backend
    /// got. The peer notes it itself; when the backend wrote the stop says nothing about it.
    fn stops(&self) -> Vec<Timestamp>;

    /// When the peer last answered the backend, by the clock that the backend got.
    fn answered_at(&self) -> Timestamp;

    /// Switches the track power at the peer itself, as its own button does.
    fn switch_by_hand(&self, power: TrackPower);

    /// Sets whether the command queue in front of the peer moves; what waits goes out with the
    /// next command at the latest.
    fn set_queue(&self, queue: QueueFlow);

    /// Whether the writer of the queue stands still in the middle of a frame, as
    /// [`QueueFlow::Stalled`] makes it.
    fn is_frame_stalled(&self) -> bool;

    /// Lets the peer take in nothing more and answer nothing.
    fn hang(&self);

    /// Presses the stop key at the peer itself.
    fn press_stop_key(&self);

    /// Cuts the connection for as long as it takes the backend to count it as lost.
    fn cut(&self);

    /// Lets the peer answer again after [`cut`](Self::cut) or [`hang`](Self::hang).
    fn restore(&self);
}

/// Sends `command` with a ticket of this moment and returns its number.
pub(crate) fn send_numbered(
    backend: &mut impl Backend,
    command: Command,
) -> Result<CommandNumber, Refusal> {
    let ticket = backend.ticket().ok_or(Refusal::Stopped)?;
    backend.send(command, ticket)
}

/// Sends `command` with a ticket of this moment.
pub(crate) fn send(backend: &mut impl Backend, command: Command) -> Result<(), Refusal> {
    send_numbered(backend, command).map(drop)
}

#[derive(Debug)]
pub(crate) struct Collector(pub(crate) Sender<Event>);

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
    let (mut backend, _lane) = connect(&fixture, events);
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
    check_connection_watchdog(&create())?;
    check_driving(&create())?;
    check_accessories(&create())?;
    check_feedback(&create())?;
    check_messages(&create())?;
    check_hanging_peer(&create())?;
    check_stops(&create)?;
    check_order(&create)?;
    check_alarms(create)
}

/// Connects to `fixture`; what the backend reports goes to `events`.
pub(crate) fn connect<F: BackendFixture>(
    fixture: &F,
    events: Sender<Event>,
) -> (F::Backend, F::Lane) {
    let sinks = Sinks {
        events: Box::new(Collector(events)),
        alarms: Box::new(NoAlarms),
        messages: Box::new(NoMessages),
    };
    fixture.connect(sinks, Box::new(FakeClock::default()))
}

fn check_reports<F: BackendFixture>(
    fixture: &F,
    backend: &mut F::Backend,
    heard: &Receiver<Event>,
) -> Result<(), Violation> {
    expect(
        "the state can be asked for",
        &send(backend, Command::ReportState),
        &Ok(()),
    )?;
    let present = fixture.track_power();
    expect_report("the state is reported when asked for", heard, present)?;
    for power in [TrackPower::On, TrackPower::Off] {
        fixture.switch_by_hand(power);
        expect_report("a change at the peer is reported", heard, power)?;
    }
    if backend.capabilities().track_power != TrackPowerSupport::Switched {
        return expect_no_switching(backend);
    }
    for power in [TrackPower::On, TrackPower::Off] {
        let sent = send(backend, Command::SwitchTrackPower(power));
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
        &send(backend, Command::SwitchTrackPower(TrackPower::On)),
        &Err(Refusal::Unsupported),
    )
}

/// Waits until the peer reports `power`; older reports may come first.
pub(crate) fn expect_report(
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

/// Waits until the peer reports what is wanted; other reports may come first.
pub(crate) fn wait_for(heard: &Receiver<Event>, is_wanted: impl Fn(Report) -> bool) -> bool {
    let end = Instant::now() + ANSWER_LIMIT;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        match heard.recv_timeout(left) {
            Ok(event) if is_wanted(event.report) => return true,
            Ok(_other) => {}
            Err(_ended) => return false,
        }
    }
}

/// The watchdog of the peer is on once it says so, and a heartbeat leaves the queue alone.
fn check_connection_watchdog<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let (mut backend, mut lane) = connect(fixture, events);
    let watchdog = backend.capabilities().connection_watchdog;
    let switched = send(&mut backend, Command::SwitchOnConnectionWatchdog);
    if watchdog == ConnectionWatchdog::None {
        return expect(
            "a watchdog that is not offered is refused",
            &switched,
            &Err(Refusal::Unsupported),
        );
    }
    expect("the watchdog can be switched on", &switched, &Ok(()))?;
    let on = Report::ConnectionWatchdog(WatchdogState::On);
    let is_on = wait_until(|| heard.try_iter().any(|event| event.report == on));
    expect("the peer says that its watchdog is on", &is_on, &true)?;
    if watchdog == ConnectionWatchdog::OfTheStation {
        return Ok(());
    }
    fixture.set_queue(QueueFlow::Blocked);
    let asked = send(&mut backend, Command::ReportState);
    expect("a command waits", &asked, &Ok(()))?;
    let beaten = lane.write_heartbeat();
    expect("the lane writes a heartbeat", &beaten, &Ok(()))?;
    let is_last = |frame| fixture.frames().last() == Some(&frame);
    let has_arrived = wait_until(|| is_last(PeerFrame::Heartbeat));
    expect("a heartbeat goes ahead of the queue", &has_arrived, &true)?;
    fixture.set_queue(QueueFlow::Free);
    let asked = send(&mut backend, Command::ReportState);
    expect("a heartbeat leaves the queue open", &asked, &Ok(()))?;
    let is_report = |frame: &&PeerFrame| **frame == PeerFrame::Command(Command::ReportState);
    let reports = || fixture.frames().iter().filter(is_report).count();
    let is_through = wait_until(|| reports() == 2);
    expect("a heartbeat voids no command", &is_through, &true)
}

pub(crate) fn wait_until(mut is_done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + ANSWER_LIMIT;
    while !is_done() {
        if Instant::now() >= end {
            return false;
        }
        thread::sleep(POLL);
    }
    true
}

/// A peer that hangs neither makes the backend wait nor counts as an answer.
fn check_hanging_peer<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let (mut backend, _lane) = connect(fixture, events);
    if backend.capabilities().track_power != TrackPowerSupport::Switched {
        return Ok(());
    }
    fixture.hang();
    while heard.try_recv().is_ok() {}
    let start = Instant::now();
    for _ in 0..FLOOD {
        let sent = send(&mut backend, Command::SwitchTrackPower(TrackPower::On));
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
