// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How every hardware backend writes the emergency stop (ADR-0011 rule 4).

use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Confirmation;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::StopLane;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;

use crate::backend_contract::BackendFixture;
use crate::backend_contract::FLOOD;
use crate::backend_contract::connect;
use crate::backend_contract::expect_report;
use crate::backend_contract::send;
use crate::backend_contract::wait_until;
use crate::contract::Violation;
use crate::contract::expect;
use crate::fake_backend::PeerFrame;
use crate::fake_backend::QueueFlow;

/// How long writing the stop may take when the peer hangs.
const WRITE_LIMIT: Duration = Duration::from_millis(50);

/// Checks the rules of the priority lane, each with a new peer from `create`.
pub(crate) fn check_stops<F: BackendFixture>(create: &impl Fn() -> F) -> Result<(), Violation> {
    check_stop(&create())?;
    check_stop_of_hanging_peer(&create())?;
    check_stop_beside_a_frame(&create())
}
/// The stop overtakes what waits, voids it, and lets nothing through until the release.
fn check_stop<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let (mut backend, mut lane) = connect(fixture, events);
    let on = Command::SwitchTrackPower(TrackPower::On);
    let can_switch = backend.capabilities().track_power == TrackPowerSupport::Switched;
    fixture.set_queue(QueueFlow::Blocked);
    for _ in 0..FLOOD {
        // The queue may refuse what it has no room for.
        let _is_taken = send(&mut backend, on).is_ok();
    }
    let before = fixture.frames().len();
    let old = backend.ticket();

    take_connection(&mut lane)?;
    let refused = send(&mut backend, Command::ReportState);
    expect(
        "a stop refuses new commands",
        &refused,
        &Err(Refusal::Stopped),
    )?;
    expect("the lane writes the stop", &lane.write_stop(), &Ok(()))?;
    let is_confirmed = wait_until(|| lane.confirmation() == Confirmation::Received);
    expect("the peer confirms the stop", &is_confirmed, &true)?;
    expect(
        "a stop ends the track power",
        &fixture.track_power(),
        &TrackPower::Off,
    )?;
    let is_told = wait_until(|| {
        heard
            .try_iter()
            .any(|event| event.report == Report::Stopped)
    });
    expect("a stop in effect is reported", &is_told, &true)?;

    lane.release();
    fixture.set_queue(QueueFlow::Free);
    let voided = old.map(|old| backend.send(on, old));
    let expected = Some(Err(if can_switch {
        Refusal::Stopped
    } else {
        Refusal::Unsupported
    }));
    expect(
        "a ticket from before the stop is void after it",
        &voided,
        &expected,
    )?;
    let asked = send(&mut backend, Command::ReportState);
    expect("the release frees the queue", &asked, &Ok(()))?;
    let is_report = |frame: &PeerFrame| *frame == PeerFrame::Command(Command::ReportState);
    let frames = || fixture.frames().split_off(before);
    let is_through = wait_until(|| frames().last().is_some_and(is_report));
    expect("the queue moves after the release", &is_through, &true)?;
    let mut frames = frames();
    frames.dedup();
    let expected = [
        PeerFrame::StopLocomotives,
        PeerFrame::StopTrackPower,
        PeerFrame::Command(Command::ReportState),
    ];
    expect(
        "the stop goes ahead of the queue, the locomotives first, and voids it",
        &frames.as_slice(),
        &expected.as_slice(),
    )?;
    expect(
        "nothing comes back on its own",
        &fixture.track_power(),
        &TrackPower::Off,
    )?;
    if can_switch {
        expect("the user can go on", &send(&mut backend, on), &Ok(()))?;
        expect_report("the user can go on", &heard, TrackPower::On)?;
    }
    Ok(())
}

/// A peer that hangs neither makes the lane wait nor counts as a confirmation.
fn check_stop_of_hanging_peer<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, _heard) = mpsc::channel();
    let (_backend, mut lane) = connect(fixture, events);
    fixture.hang();
    take_connection(&mut lane)?;
    let start = Instant::now();
    // The connection may refuse the stop once its buffers are full.
    let _is_written = lane.write_stop().is_ok();
    let is_quick = start.elapsed() < WRITE_LIMIT;
    expect("the lane does not wait for the peer", &is_quick, &true)?;
    expect(
        "only the peer confirms a stop",
        &lane.confirmation(),
        &Confirmation::Missing,
    )
}

pub(crate) fn take_connection(lane: &mut impl StopLane) -> Result<(), Violation> {
    lane.hold();
    let is_clear = wait_until(|| lane.is_clear());
    expect(
        "the queue gives the connection to the lane",
        &is_clear,
        &true,
    )
}

/// A writer that stands still in the middle of a frame holds up neither the stop nor its way to the
/// peer, and a stop written after its frame ends whatever the frame has started.
fn check_stop_beside_a_frame<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, _heard) = mpsc::channel();
    let (mut backend, mut lane) = connect(fixture, events);
    if backend.capabilities().track_power != TrackPowerSupport::Switched {
        return Ok(());
    }
    fixture.set_queue(QueueFlow::Stalled);
    let is_right = thread::scope(|scope| {
        let backend = &mut backend;
        scope.spawn(move || send(backend, Command::SwitchTrackPower(TrackPower::On)));
        let is_right = stop_beside_a_frame(fixture, &mut lane);
        // The writer ends whatever has come out.
        fixture.set_queue(QueueFlow::Free);
        is_right
    });
    is_right?;
    let is_clear = wait_until(|| lane.is_clear());
    expect("the frame goes on after the stop", &is_clear, &true)?;
    take_connection(&mut lane)?;
    expect("the lane writes the stop", &lane.write_stop(), &Ok(()))?;
    let is_confirmed = wait_until(|| lane.confirmation() == Confirmation::Received);
    expect("the peer confirms the stop", &is_confirmed, &true)?;
    expect(
        "a stop after the frame ends what the frame started",
        &fixture.track_power(),
        &TrackPower::Off,
    )
}

fn stop_beside_a_frame<F: BackendFixture>(
    fixture: &F,
    lane: &mut F::Lane,
) -> Result<(), Violation> {
    let is_begun = wait_until(|| !lane.is_clear());
    expect("a frame that is being written is marked", &is_begun, &true)?;
    let start = Instant::now();
    lane.hold();
    expect("the lane writes the stop", &lane.write_stop(), &Ok(()))?;
    let is_quick = start.elapsed() < WRITE_LIMIT;
    expect("the lane does not wait for the frame", &is_quick, &true)?;
    let has_arrived = wait_until(|| fixture.stops().len() == 1);
    expect("the stop arrives without the frame", &has_arrived, &true)?;
    expect("the frame is still marked", &lane.is_clear(), &false)
}
