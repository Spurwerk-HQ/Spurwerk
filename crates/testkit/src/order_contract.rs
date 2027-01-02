// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How every hardware backend tells which commands a report takes into account.

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::Instant;

use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::CommandNumber;
use spwk_hal::api::Event;
use spwk_hal::api::Report;
use spwk_hal::api::StopLane;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;

use crate::backend_contract::ANSWER_LIMIT;
use crate::backend_contract::BackendFixture;
use crate::backend_contract::connect;
use crate::backend_contract::send_numbered;
use crate::backend_contract::wait_until;
use crate::contract::Violation;
use crate::contract::expect;
use crate::fake_backend::QueueFlow;
use crate::stop_contract::take_connection;

const ON: Command = Command::SwitchTrackPower(TrackPower::On);

/// Checks the order of commands and reports, each time with a new peer from `create`.
pub(crate) fn check_order<F: BackendFixture>(create: &impl Fn() -> F) -> Result<(), Violation> {
    check_reports_after_a_stop(&create())?;
    check_stop_beside_a_frame(&create())
}

/// The last command that the first report of `report` covers from now on.
fn covered(heard: &Receiver<Event>, report: Report) -> Option<CommandNumber> {
    let end = Instant::now() + ANSWER_LIMIT;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        let event = heard.recv_timeout(left).ok()?;
        if event.report == report {
            return Some(event.covers);
        }
    }
}

/// A stop covers what it voids, and nobody can take it for the answer to a later command.
fn check_reports_after_a_stop<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let (mut backend, mut lane) = connect(fixture, events);
    if backend.capabilities().track_power != TrackPowerSupport::Switched {
        return Ok(());
    }
    fixture.set_queue(QueueFlow::Blocked);
    let voided = send_numbered(&mut backend, ON).ok();
    expect("a command waits", &voided.is_some(), &true)?;
    take_connection(&mut lane)?;
    expect("the lane writes the stop", &lane.write_stop(), &Ok(()))?;
    let stopped = covered(&heard, Report::Stopped);
    let is_covered = stopped >= voided;
    expect("a stop covers what it voids", &is_covered, &true)?;

    lane.release();
    fixture.set_queue(QueueFlow::Free);
    let later = send_numbered(&mut backend, ON).ok();
    let is_later = later > stopped;
    expect("a stop covers no later command", &is_later, &true)?;
    let answered = covered(&heard, Report::TrackPower(TrackPower::On));
    let is_covered = answered >= later;
    expect("a report covers what it answers", &is_covered, &true)?;
    let next = send_numbered(&mut backend, Command::ReportState).ok();
    let is_later = next > answered;
    expect("a report covers no later command", &is_later, &true)
}

/// A frame that the stop could not wait for may have been too far on to be given up.
fn check_stop_beside_a_frame<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, heard) = mpsc::channel();
    let (mut backend, mut lane) = connect(fixture, events);
    if backend.capabilities().track_power != TrackPowerSupport::Switched {
        return Ok(());
    }
    fixture.set_queue(QueueFlow::Stalled);
    let (stopped, begun) = thread::scope(|scope| {
        let backend = &mut backend;
        let writer = scope.spawn(move || send_numbered(backend, ON));
        let is_begun = wait_until(|| !lane.is_clear());
        lane.hold();
        let is_written = lane.write_stop().is_ok();
        let stopped = covered(&heard, Report::Stopped);
        fixture.set_queue(QueueFlow::Free);
        let begun = writer.join().ok().and_then(Result::ok);
        (stopped.filter(|_| is_begun && is_written), begun)
    });
    expect("the stop is reported", &stopped.is_some(), &true)?;
    let is_open = begun > stopped;
    expect("a stop beside a frame leaves it open", &is_open, &true)?;
    take_connection(&mut lane)?;
    expect("the lane writes the stop", &lane.write_stop(), &Ok(()))?;
    let is_covered = covered(&heard, Report::Stopped) >= begun;
    expect("a stop after the frame covers it", &is_covered, &true)
}
