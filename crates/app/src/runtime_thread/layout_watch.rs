// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whether the layout may run on without the program, for everyone who cannot wait for the runtime.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use spwk_runtime::api::Snapshot;

/// Whether trains may go on without the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LayoutState {
    /// No track has power.
    Off,
    /// Some track has power or may have it.
    MayRunOn,
}

/// What the runtime knows, and how much has come in that it does not know yet.
#[derive(Debug, Default)]
pub(super) struct Knowledge {
    /// How many requests and events came in.
    received: AtomicU64,
    /// How many of them the runtime had dealt with when it last found that no track has power, and
    /// one; or 0 while it works or knows better.
    off_after: AtomicU64,
}

impl LayoutState {
    pub(super) fn of(snapshot: &Snapshot) -> Self {
        if snapshot.may_run_on() {
            Self::MayRunOn
        } else {
            Self::Off
        }
    }
}

impl Knowledge {
    /// Notes that something comes in, before the runtime can find it. Until the runtime has dealt
    /// with it the layout may run on.
    pub(super) fn receive(&self) {
        self.received.fetch_add(1, Ordering::SeqCst);
    }

    /// Takes back a [`receive`](Self::receive) that never reached the runtime and never will.
    pub(super) fn withdraw(&self) {
        self.received.fetch_sub(1, Ordering::SeqCst);
    }

    /// Notes that the runtime works. A command that switches the power on may be under way, also
    /// when it hangs.
    pub(super) fn begin_work(&self) {
        self.off_after.store(0, Ordering::SeqCst);
    }

    /// Notes what the runtime found after it had dealt with the first `handled` that came in.
    pub(super) fn end_work(&self, state: LayoutState, handled: u64) {
        let code = match state {
            LayoutState::Off => handled.saturating_add(1),
            LayoutState::MayRunOn => 0,
        };
        self.off_after.store(code, Ordering::SeqCst);
    }

    /// The layout may run on until the runtime knows better.
    pub(super) fn state(&self) -> LayoutState {
        // What came in between the two looks counts as well.
        let off_after = self.off_after.load(Ordering::SeqCst);
        let received = self.received.load(Ordering::SeqCst);
        if off_after == received.saturating_add(1) {
            LayoutState::Off
        } else {
            LayoutState::MayRunOn
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_may_run_on_until_the_runtime_has_dealt_with_everything() {
        let knowledge = Knowledge::default();
        assert_eq!(knowledge.state(), LayoutState::MayRunOn, "nothing is known");
        knowledge.end_work(LayoutState::Off, 0);
        assert_eq!(knowledge.state(), LayoutState::Off);
        knowledge.receive();
        assert_eq!(knowledge.state(), LayoutState::MayRunOn);
        // The runtime was still busy with what came in before.
        knowledge.end_work(LayoutState::Off, 0);
        assert_eq!(knowledge.state(), LayoutState::MayRunOn);
        knowledge.end_work(LayoutState::Off, 1);
        assert_eq!(knowledge.state(), LayoutState::Off);
        knowledge.begin_work();
        assert_eq!(knowledge.state(), LayoutState::MayRunOn);
        knowledge.end_work(LayoutState::MayRunOn, 1);
        assert_eq!(knowledge.state(), LayoutState::MayRunOn);
    }

    #[test]
    fn a_request_that_was_refused_leaves_the_knowledge_as_it_was() {
        let knowledge = Knowledge::default();
        knowledge.end_work(LayoutState::Off, 0);
        knowledge.receive();
        knowledge.withdraw();
        assert_eq!(knowledge.state(), LayoutState::Off);
    }
}
