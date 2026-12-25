// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station whose connection breaks and returns while the runtime hangs.

use std::thread;

use spwk_hal::api::TrackPower;
use spwk_runtime::api::LayoutPower;
use spwk_runtime::api::Request;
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

/// Asks twice for the track power of `peer`, once in the call that hangs and once behind it, and lets
/// the connection break and return meanwhile. Neither request may switch the power on.
pub(in crate::fault_injection) fn reconnect<F: Peer>(
    peer: &F,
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
        hang.arm();
        let _taken = operation.runtime.ask(power_on);
        let is_hanging = wait_until(|| hang.is_hanging(), Failure::NoStart);
        let _taken = operation.runtime.ask(power_on);
        peer.cut();
        peer.restore();
        thread::sleep(AFTERMATH);
        hang.end();
        is_hanging?;
        thread::sleep(LONG_AFTERMATH);
        if peer.track_power() == TrackPower::Off {
            Ok(())
        } else {
            Err(Failure::CommandAfterStop)
        }
    });
    outcome.unwrap()
}
