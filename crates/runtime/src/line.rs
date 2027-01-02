// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The way of the runtime's commands to a backend.

use std::sync::Arc;

use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::CommandNumber;
use spwk_hal::api::Refusal;
use spwk_hal::api::Turn;
use spwk_hal::api::Turns;

/// The turn in which the runtime works. Nothing that was asked for before it is still wanted.
#[derive(Debug)]
pub(crate) struct Clearance {
    turns: Arc<Turns>,
    turn: Turn,
}

/// Sends commands to one backend, as long as the turn lasts.
#[derive(Debug)]
pub(crate) struct Line<'a> {
    backend: &'a mut dyn Backend,
    clearance: &'a Clearance,
}

impl Clearance {
    pub(crate) fn new(turns: Arc<Turns>) -> Self {
        let turn = turns.now();
        Self { turns, turn }
    }

    #[cfg(test)]
    pub(crate) const fn turns(&self) -> &Arc<Turns> {
        &self.turns
    }

    /// Takes the present turn; returns whether it is a new one.
    pub(crate) fn renew(&mut self) -> bool {
        let before = self.turn;
        self.turn = self.turns.now();
        self.turn != before
    }

    /// Whether what was asked for in turn `asked` may still happen.
    pub(crate) fn covers(&self, asked: Turn) -> bool {
        asked == self.turn && asked.is_free()
    }

    pub(crate) fn line<'a>(&'a self, backend: &'a mut dyn Backend) -> Line<'a> {
        Line {
            backend,
            clearance: self,
        }
    }
}

impl Line<'_> {
    /// Sends `command` unless a stop came in between, and returns its number.
    pub(crate) fn send(&mut self, command: Command) -> Result<CommandNumber, Refusal> {
        // The ticket comes first: a stop after this look at the turn voids it.
        let ticket = self.backend.ticket().ok_or(Refusal::Stopped)?;
        if !self.clearance.covers(self.clearance.turns.now()) {
            return Err(Refusal::Stopped);
        }
        self.backend.send(command, ticket)
    }
}
