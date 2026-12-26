// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What happens on the tracks of a rig.

use std::time::Duration;

use spwk_hal::api::Command;
use spwk_hal::api::LocomotiveCommand;
use spwk_hal::api::SpeedStep;
use spwk_hal::api::TrackPower;
use spwk_runtime::api::DrivingRequest;
use spwk_runtime::api::LayoutPower;
use spwk_runtime::api::Request;
use spwk_shared_kernel::api::Timestamp;
use spwk_testkit::api::PeerFrame;
use spwk_ui::api::OperationDesk as _;
use spwk_ui::api::StopDesk as _;
use spwk_ui::api::Supervision as _;

use crate::fault_injection::Failure;
use crate::fault_injection::Peer;
use crate::fault_injection::REST_LIMIT;
use crate::fault_injection::fault;
use crate::fault_injection::rig::Running;
use crate::fault_injection::wait_until;
use crate::fault_injection::wait_within;

pub(super) fn track_power(operation: &mut Running) -> LayoutPower {
    operation.runtime.snapshot().track_power()
}

/// Gives every track power and lets a locomotive drive.
pub(super) fn start_train<F: Peer>(peers: [&F; 2], operation: &mut Running) -> Result<(), Failure> {
    wait_until(
        || track_power(operation) == LayoutPower::Off,
        Failure::NoStart,
    )?;
    for peer in peers {
        peer.switch_by_hand(TrackPower::On);
    }
    wait_until(
        || track_power(operation) == LayoutPower::On,
        Failure::NoStart,
    )?;
    let follow = Request::Drive(fault::locomotive(), DrivingRequest::Follow);
    let _taken = operation.runtime.ask(follow);
    let is_known = |operation: &mut Running| {
        let mut connections = operation.runtime.snapshot().connections.iter();
        connections.any(|one| one.locomotives.iter().any(|one| one.motion.is_some()))
    };
    wait_until(|| is_known(operation), Failure::NoStart)?;
    let _taken = operation.runtime.ask(fault::drive());
    let is_driving = |peer: &F| peer.motion(fault::locomotive()).speed == fault::speed();
    wait_until(|| peers.into_iter().any(is_driving), Failure::NoStart)
}

/// How long after `cause` the first stop after `before` others arrived at `peer`.
pub(super) fn arrival<F: Peer>(
    peer: &F,
    before: usize,
    cause: Timestamp,
) -> Result<Duration, Failure> {
    wait_until(|| peer.stops().len() > before, Failure::Lost)?;
    let arrived_at = peer.stops()[before];
    if arrived_at < cause {
        return Err(Failure::Early);
    }
    Ok(arrived_at.since(cause))
}

/// How long after `cause` the track of `peer` lost its power for good, or no time when it had none.
pub(super) fn effect<F: Peer>(peer: &F, cause: Timestamp) -> Result<Duration, Failure> {
    wait_until(|| peer.track_power() == TrackPower::Off, Failure::NoEffect)?;
    let ended_at = peer.power_changed_at();
    Ok(ended_at.map_or(Duration::ZERO, |ended_at| ended_at.since(cause)))
}

/// Releases every stop until none is left.
pub(super) fn release(operation: &mut Running) -> Result<(), Failure> {
    wait_until(|| operation.stop.state().stop.is_some(), Failure::NoRelease)?;
    let is_released = || {
        // Whoever releases it does so in a window.
        operation.windows.beat();
        let stop = operation.stop.state().stop;
        if let Some(stop) = stop {
            operation.stop.release(stop.number);
        }
        stop.is_none()
    };
    wait_until(is_released, Failure::NoRelease)
}

/// What reached the peers after their first stop.
fn frames_after_stop<F: Peer>(peers: &[&F]) -> impl Iterator<Item = PeerFrame> {
    let is_before = |frame: &PeerFrame| *frame != PeerFrame::StopLocomotives;
    let frames = peers.iter().map(|peer| peer.frames());
    frames.flat_map(move |frames| frames.into_iter().skip_while(is_before))
}

/// No command at all follows a stop that is not released yet.
pub(super) fn expect_no_command<F: Peer>(peers: &[&F]) -> Result<(), Failure> {
    let is_command = |frame| matches!(frame, PeerFrame::Command(_));
    if frames_after_stop(peers).any(is_command) {
        return Err(Failure::CommandAfterStop);
    }
    Ok(())
}

/// Nothing that was asked for before the stop happens after its release: every track loses its power
/// for good and every locomotive stands.
pub(super) fn expect_rest<F: Peer>(peers: [&F; 2]) -> Result<(), Failure> {
    let can_start = |frame| {
        matches!(
            frame,
            PeerFrame::Command(
                Command::SwitchTrackPower(TrackPower::On)
                    | Command::Accessory(..)
                    | Command::Locomotive(
                        _,
                        LocomotiveCommand::Drive(_) | LocomotiveCommand::Switch(..)
                    )
            )
        )
    };
    if frames_after_stop(&peers).any(can_start) {
        return Err(Failure::CommandAfterRelease);
    }
    wait_within(
        REST_LIMIT,
        || is_at_rest(peers),
        Failure::CommandAfterRelease,
    )
}

pub(super) fn is_at_rest<F: Peer>(peers: [&F; 2]) -> bool {
    peers.into_iter().all(|peer| {
        let speed = peer.motion(fault::locomotive()).speed;
        peer.track_power() == TrackPower::Off && speed == SpeedStep::STOP
    })
}
