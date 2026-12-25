// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Until when what a peer has said about the stop holds.

use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;

use spwk_hal::api::LinkState;

/// Counts everything after which a stop has to be confirmed anew: the connection was lost or
/// returned, the peer undid the stop, or someone stopped the layout again.
#[derive(Debug, Default)]
pub(super) struct Epochs(
    /// Odd while the connection is lost.
    AtomicU32,
);

/// The time between two of these events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Epoch(u32);

impl Epochs {
    pub(super) fn now(&self) -> Epoch {
        Epoch(self.0.load(Ordering::SeqCst))
    }

    /// Begins another epoch, in which the connection is as it was.
    pub(super) fn begin(&self) {
        self.change(Epoch::link);
    }

    /// Begins another epoch, in which the connection is in this state.
    pub(super) fn begin_with(&self, link: LinkState) {
        self.change(|_| link);
    }

    fn change(&self, link: impl Fn(Epoch) -> LinkState) {
        let order = Ordering::SeqCst;
        self.0.update(order, order, |code| {
            let is_lost = link(Epoch(code)) == LinkState::Lost;
            (code | 1).wrapping_add(1) | u32::from(is_lost)
        });
    }
}

impl Epoch {
    pub(super) const fn new(code: u32) -> Self {
        Self(code)
    }

    pub(super) const fn code(self) -> u32 {
        self.0
    }

    /// The state of the connection during this epoch.
    pub(super) const fn link(self) -> LinkState {
        if self.0.is_multiple_of(2) {
            LinkState::Up
        } else {
            LinkState::Lost
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_begins_another_epoch_and_only_the_connection_changes_its_state() {
        let epochs = Epochs(AtomicU32::new(u32::MAX - 4));
        epochs.begin_with(LinkState::Up);
        let mut before = epochs.now();
        for link in [
            LinkState::Lost,
            LinkState::Lost,
            LinkState::Up,
            LinkState::Up,
        ] {
            epochs.begin_with(link);
            let changed = epochs.now();
            epochs.begin();
            let again = epochs.now();
            assert!(changed != before && again != changed);
            assert_eq!([changed.link(), again.link()], [link, link]);
            before = again;
        }
    }
}
