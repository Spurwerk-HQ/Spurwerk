// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What stops the layout of a rig, and from when on it counts.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::CONNECTION_LIMIT;
use spwk_hal::api::TrackPower;
use spwk_shared_kernel::api::Clock as _;
use spwk_shared_kernel::api::Timestamp;
use spwk_ui::api::StopTrigger as _;
use spwk_ui::api::Supervision as _;

use crate::fault_injection::Cause;
use crate::fault_injection::Peer;
use crate::fault_injection::rig::Rig;
use crate::fault_injection::rig::Running;
use crate::fault_injection::screen::Screen;
use crate::runtime_thread::LayoutState;
use crate::session_end;

impl Cause {
    /// How long the path waits before it counts this as a cause.
    pub(super) const fn limit(self) -> Duration {
        match self {
            Self::Silence(silent) => silent.limit(),
            Self::SilentPeer => CONNECTION_LIMIT,
            Self::Control
            | Self::Shortcut
            | Self::Quit
            | Self::StopKey
            | Self::LostConnection
            | Self::End
            | Self::SystemEnd => Duration::ZERO,
        }
    }

    /// Those of `peers` that the stop reaches, and those that answer only after its release.
    pub(super) fn split<'a, F: Peer>(self, peers: &'a [&'a F; 2]) -> (&'a [&'a F], &'a [&'a F]) {
        match self {
            Self::LostConnection => peers.split_at(1),
            Self::Quit => (peers, peers),
            // Its cable is intact, so the stop still arrives there.
            Self::SilentPeer => (peers, &peers[1..]),
            Self::Control
            | Self::Shortcut
            | Self::StopKey
            | Self::End
            | Self::SystemEnd
            | Self::Silence(_) => (peers, &[]),
        }
    }

    /// Those of `peers` that do at once what the stop says; one that hangs only takes it in.
    pub(super) fn obeying<'a, F: Peer>(self, peers: &'a [&'a F; 2]) -> &'a [&'a F] {
        match self {
            Self::LostConnection | Self::SilentPeer => &peers[..1],
            Self::Quit => &[],
            Self::Control
            | Self::Shortcut
            | Self::StopKey
            | Self::End
            | Self::SystemEnd
            | Self::Silence(_) => peers,
        }
    }
}

impl<F: Peer> Rig<'_, F> {
    /// Causes the stop and returns when. The end of the program takes `kept`.
    pub(super) fn cause_stop(
        &self,
        cause: Cause,
        screen: &mut Screen,
        kept: &mut Option<Running>,
    ) -> Timestamp {
        let clock = self.clock;
        let Some(operation) = kept.take_if(|_| cause == Cause::End) else {
            let at = clock.now();
            if let Some(operation) = kept {
                self.stop_through(cause, screen, operation);
            }
            return match cause {
                Cause::Silence(Watched::Runtime) => self.hang.passed_at().unwrap(),
                Cause::SilentPeer => self.peers[1].answered_at(),
                Cause::Silence(Watched::Windows)
                | Cause::Control
                | Cause::Shortcut
                | Cause::Quit
                | Cause::StopKey
                | Cause::LostConnection
                | Cause::End
                | Cause::SystemEnd => at,
            };
        };
        // It waits for the runtime, which may hang until the stop has arrived.
        let (start, started) = mpsc::channel();
        thread::spawn(move || {
            start.send(clock.now()).unwrap();
            drop(operation);
        });
        started.recv().unwrap()
    }

    fn stop_through(&self, cause: Cause, screen: &mut Screen, operation: &Running) {
        let [first, second] = self.peers;
        let layout = operation.runtime.layout();
        match cause {
            Cause::Control if screen.press() => operation.trigger.trigger(StopInput::Control),
            Cause::Shortcut => operation.trigger.trigger(StopInput::Shortcut),
            Cause::Quit if layout.state() == LayoutState::MayRunOn => {
                operation.trigger.trigger(StopInput::Quit);
            }
            Cause::StopKey => first.press_stop_key(),
            Cause::SystemEnd => {
                // A peer that is slow or hangs may hold it up longer than the test waits.
                let _outcome =
                    session_end::stop_layout(&operation.trigger, &layout, StopInput::SystemEnd);
            }
            Cause::LostConnection => {
                // The injection may have switched it off.
                second.switch_by_hand(TrackPower::On);
                second.cut();
            }
            Cause::SilentPeer => {
                second.switch_by_hand(TrackPower::On);
                second.hang();
            }
            // The last sign of life.
            Cause::Silence(Watched::Windows) => operation.windows.beat(),
            Cause::Silence(Watched::Runtime) | Cause::End | Cause::Control | Cause::Quit => {}
        }
    }
}
