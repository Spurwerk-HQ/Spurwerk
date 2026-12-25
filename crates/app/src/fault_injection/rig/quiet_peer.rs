// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A command station that is silent for about as long as the limit of a lost connection.

use std::thread;
use std::time::Duration;

use spwk_hal::api::CONNECTION_LIMIT;
use spwk_hal::api::TrackPower;
use spwk_shared_kernel::api::Clock as _;
use spwk_ui::api::StopDesk as _;

use crate::fault_injection::Failure;
use crate::fault_injection::Peer;
use crate::fault_injection::rig::AFTERMATH;
use crate::fault_injection::rig::Running;
use crate::fault_injection::rig::connect;
use crate::fault_injection::rig::layout;
use crate::fault_injection::rig::plug;
use crate::fault_injection::wait_until;
use crate::operation;
use crate::system_clock::SystemClock;

/// Lets the second of `peers` answer again after a `silence` since its last answer.
///
/// Either nobody counts it as lost and both layouts run on, or both stop. A silence of at least the
/// limit always stops them.
pub(in crate::fault_injection) fn fall_silent<F: Peer>(
    peers: [&F; 2],
    silence: Duration,
) -> Result<(), Failure> {
    let clock = SystemClock::new();
    let plugs = vec![
        plug(1, |sinks| connect(peers[0], sinks, clock)),
        plug(2, |sinks| connect(peers[1], sinks, clock)),
    ];
    let outcome = operation::run(clock, plugs, |_, mut operation| {
        layout::start_train(peers, &mut operation)?;
        let [_, quiet] = peers;
        quiet.hang();
        let returns_at = quiet.answered_at().after(silence);
        thread::sleep(returns_at.since(clock.now()));
        quiet.restore();
        thread::sleep(AFTERMATH);
        let has_stopped = |operation: &mut Running| operation.stop.state().stop.is_some();
        if silence < CONNECTION_LIMIT && !has_stopped(&mut operation) {
            let runs_on = |peer: &F| {
                let is_powered = peer.track_power() == TrackPower::On;
                is_powered && peer.stops().is_empty()
            };
            return if peers.into_iter().all(runs_on) {
                Ok(())
            } else {
                Err(Failure::Early)
            };
        }
        wait_until(|| has_stopped(&mut operation), Failure::Lost)?;
        let is_confirmed = || operation.stop.state().is_confirmed();
        wait_until(is_confirmed, Failure::Lost)?;
        if layout::is_at_rest(peers) {
            Ok(())
        } else {
            Err(Failure::Lost)
        }
    });
    outcome.unwrap()
}
