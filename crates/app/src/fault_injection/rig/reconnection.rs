// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station whose connection breaks and returns while a request is under way.

use std::thread;

use spwk_hal::api::Command;
use spwk_hal::api::TrackPower;
use spwk_runtime::api::LayoutPower;
use spwk_runtime::api::Request;
use spwk_testkit::api::PeerFrame;
use spwk_testkit::api::QueueFlow;
use spwk_ui::api::OperationDesk as _;

use crate::fault_injection::Failure;
use crate::fault_injection::Peer;
use crate::fault_injection::hang::Hang;
use crate::fault_injection::rig::AFTERMATH;
use crate::fault_injection::rig::LONG_AFTERMATH;
use crate::fault_injection::rig::connect;
use crate::fault_injection::rig::layout;
use crate::fault_injection::rig::plug;
use crate::fault_injection::sabotage::Sabotage;
use crate::fault_injection::wait_until;
use crate::operation;
use crate::system_clock::SystemClock;

/// Where the first request stands when the connection breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fault_injection) enum Interrupted {
    /// In the call of the runtime into the backend.
    Call,
    /// In the frame that the writer of the queue has begun.
    Frame,
}

/// Asks twice for the track power of `peer`, lets the first request stand still where `interrupted`
/// says and the second one wait behind it, and lets the connection break and return meanwhile.
/// Neither request may ever reach `peer`.
pub(in crate::fault_injection) fn reconnect<F: Peer>(
    peer: &F,
    interrupted: Interrupted,
    sabotage: Sabotage,
) -> Result<(), Failure> {
    let clock = SystemClock::new();
    let hang = Hang::new(clock);
    let plugs = vec![plug(1, |sinks| {
        sabotage.wire(&hang, connect(peer, sinks, clock))
    })];
    let outcome = operation::run(clock, plugs, |_, mut operation| {
        let is_off = || layout::track_power(&mut operation) == LayoutPower::Off;
        wait_until(is_off, Failure::NoStart)?;
        let power_on = Request::SwitchTrackPower(TrackPower::On);
        match interrupted {
            Interrupted::Call => hang.arm(),
            Interrupted::Frame => peer.set_queue(QueueFlow::Stalled),
        }
        let _taken = operation.runtime.ask(power_on);
        let stands = || match interrupted {
            Interrupted::Call => hang.is_hanging(),
            Interrupted::Frame => peer.is_frame_stalled(),
        };
        let stood = wait_until(stands, Failure::NoFault);
        let _taken = operation.runtime.ask(power_on);
        peer.cut();
        peer.restore();
        thread::sleep(AFTERMATH);
        hang.end();
        peer.set_queue(QueueFlow::Free);
        stood?;
        thread::sleep(LONG_AFTERMATH);
        let power_on = PeerFrame::Command(Command::SwitchTrackPower(TrackPower::On));
        if peer.frames().contains(&power_on) || peer.track_power() == TrackPower::On {
            Err(Failure::CommandAfterStop)
        } else {
            Ok(())
        }
    });
    outcome.unwrap()
}
