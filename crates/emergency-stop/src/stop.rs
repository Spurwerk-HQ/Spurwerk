// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One emergency stop and what became of it.

use std::num::NonZeroU64;

use spwk_hal::api::ConnectionId;
use spwk_shared_kernel::api::Timestamp;

/// Tells the stops of a session apart, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StopNumber(NonZeroU64);

impl StopNumber {
    /// The first stop of a session.
    pub const FIRST: Self = Self(NonZeroU64::MIN);

    /// The stop with this number.
    #[must_use]
    pub const fn new(number: NonZeroU64) -> Self {
        Self(number)
    }

    /// Its number.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }

    /// The stop after this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

/// What can trigger the emergency stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StopInput {
    /// The control on the screen.
    Control,
    /// The keyboard shortcut.
    Shortcut,
}

impl StopInput {
    /// Every input.
    pub const ALL: [Self; 2] = [Self::Control, Self::Shortcut];
}

/// An emergency stop that is not released yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    /// Its number in this session.
    pub number: StopNumber,
    /// What triggered it first.
    pub input: StopInput,
    /// When it was triggered.
    pub at: Timestamp,
}

/// How far the stop has come at one backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LaneProgress {
    /// The lane has it and has not written it yet.
    #[default]
    Sending,
    /// It is written and not confirmed yet.
    Sent,
    /// The peer has confirmed it.
    Confirmed,
    /// The peer has not confirmed it in time, so the connection counts as lost.
    Lost,
}

/// A backend and how far the present stop has come there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneState {
    /// The connection of the backend.
    pub id: ConnectionId,
    /// The name that the user gave it.
    pub name: String,
    /// How far the stop has come.
    pub progress: LaneProgress,
}
