// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An accessory that is switched through a command station.

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessoryCommand;
use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Refusal;
use spwk_hal::api::TurnoutPosition;
use spwk_shared_kernel::api::Timestamp;

use crate::runtime::CONFIRMATION_LIMIT;
use crate::snapshot::AccessoryState;

/// What an accessory was told and what is known about it.
#[derive(Debug)]
pub(crate) struct Accessory {
    address: AccessoryAddress,
    reported: Option<TurnoutPosition>,
    /// What it was told and has not reported yet.
    told: Option<Told>,
    /// When it is asked for again, because it could not be asked for.
    asks_at: Option<Timestamp>,
}

#[derive(Clone, Copy, Debug)]
struct Told {
    position: TurnoutPosition,
    deadline: Timestamp,
}

impl Accessory {
    pub(crate) const fn new(address: AccessoryAddress) -> Self {
        Self {
            address,
            reported: None,
            told: None,
            asks_at: None,
        }
    }

    pub(crate) fn state(&self) -> AccessoryState {
        AccessoryState {
            address: self.address,
            position: self.reported,
            switching_to: self.told.map(|told| told.position),
        }
    }

    /// Forgets everything and asks for its state again.
    pub(crate) fn follow(&mut self, backend: &mut dyn Backend, now: Timestamp) {
        self.lose();
        let asked = self.send(backend, AccessoryCommand::Follow);
        let is_worth_repeating = asked.is_err_and(|refusal| refusal != Refusal::Unsupported);
        self.asks_at = is_worth_repeating.then(|| now.after(CONFIRMATION_LIMIT));
    }

    /// Forgets everything while the command station cannot be reached.
    pub(crate) const fn lose(&mut self) {
        *self = Self::new(self.address);
    }

    pub(crate) fn set(
        &mut self,
        position: TurnoutPosition,
        backend: &mut dyn Backend,
        now: Timestamp,
    ) {
        match self.send(backend, AccessoryCommand::Set(position)) {
            Ok(()) => {
                let deadline = now.after(CONFIRMATION_LIMIT);
                self.told = Some(Told { position, deadline });
            }
            // It stays as it is.
            Err(_) => self.told = None,
        }
    }

    pub(crate) fn hear(&mut self, position: Option<TurnoutPosition>) {
        self.reported = position;
        self.told.take_if(|told| Some(told.position) == position);
    }

    /// The emergency stop is in effect: what was asked for before is void.
    pub(crate) const fn halt(&mut self) {
        self.told = None;
    }

    pub(crate) fn deadline(&self) -> Option<Timestamp> {
        let told = self.told.map(|told| told.deadline);
        told.into_iter().chain(self.asks_at).min()
    }

    /// Gives up on what was not confirmed; nothing is known until the command station reports.
    pub(crate) fn pass_time(&mut self, backend: &mut dyn Backend, now: Timestamp) {
        if self.deadline().is_some_and(|deadline| deadline <= now) {
            self.follow(backend, now);
        }
    }

    fn send(&self, backend: &mut dyn Backend, command: AccessoryCommand) -> Result<(), Refusal> {
        backend.send(Command::Accessory(self.address, command))
    }
}
