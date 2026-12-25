// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Editing the Collection with undo and redo.

use std::collections::BTreeSet;

use spwk_rolling_stock::api::Vehicle;
use spwk_shared_kernel::api::ObjectId;

use crate::collection::Change;
use crate::collection::Collection;
use crate::command::CollectionCommand;
use crate::command::CollectionCommandError;
use crate::command::CollectionEdit;

/// The Collection with the history of its edits.
#[derive(Clone, Debug)]
pub struct CollectionEditor {
    collection: Collection,
    done: Vec<Step>,
    undone: Vec<Step>,
    /// The number of the last step made, which no other step gets.
    last_number: u64,
    /// The state that needs no saving, or `None` if every one does.
    saved: Option<u64>,
}

/// One edit, which takes effect as a whole.
#[derive(Clone, Debug)]
struct Step {
    number: u64,
    edit: CollectionEdit,
    changes: Vec<Change>,
}

/// The number of the state before the first step.
const START: u64 = 0;

impl Step {
    fn touched(&self) -> BTreeSet<ObjectId> {
        self.changes.iter().map(|change| change.id).collect()
    }
}

impl Default for CollectionEditor {
    fn default() -> Self {
        Self::new(Collection::default())
    }
}

impl CollectionEditor {
    /// The Collection as its file holds it, or an empty one, which needs no file yet.
    #[must_use]
    pub const fn new(collection: Collection) -> Self {
        Self::with(collection, Some(START))
    }

    /// A Collection that holds something that its file does not.
    #[must_use]
    pub const fn recovered(collection: Collection) -> Self {
        Self::with(collection, None)
    }

    const fn with(collection: Collection, saved: Option<u64>) -> Self {
        Self {
            collection,
            done: Vec::new(),
            undone: Vec::new(),
            last_number: START,
            saved,
        }
    }

    /// The Collection as it stands.
    #[must_use]
    pub const fn collection(&self) -> &Collection {
        &self.collection
    }

    /// The number of the state, which returns when the state does.
    #[must_use]
    pub fn state(&self) -> u64 {
        self.done.last().map_or(START, |step| step.number)
    }

    /// Whether the Collection holds something that its file does not.
    #[must_use]
    pub fn is_changed(&self) -> bool {
        self.saved != Some(self.state())
    }

    /// Notes that the file holds the state with this number.
    pub const fn mark_saved(&mut self, state: u64) {
        self.saved = Some(state);
    }

    /// The edit that [`undo`](Self::undo) would undo.
    #[must_use]
    pub fn next_undo(&self) -> Option<CollectionEdit> {
        self.done.last().map(|step| step.edit)
    }

    /// The edit that [`redo`](Self::redo) would do again.
    #[must_use]
    pub fn next_redo(&self) -> Option<CollectionEdit> {
        self.undone.last().map(|step| step.edit)
    }

    /// Does what a command asks for, as one step of the history, and returns the vehicles that it
    /// touched, which are none if nothing changes.
    ///
    /// # Errors
    ///
    /// The error says why the Collection stays as it is.
    pub fn execute(
        &mut self,
        command: CollectionCommand,
    ) -> Result<BTreeSet<ObjectId>, CollectionCommandError> {
        let edit = command.edit();
        let changes = self.changes(command)?;
        if changes.is_empty() {
            return Ok(BTreeSet::new());
        }
        self.last_number += 1;
        let step = Step {
            number: self.last_number,
            edit,
            changes,
        };
        let touched = step.touched();
        self.apply(step);
        self.undone.clear();
        Ok(touched)
    }

    /// Undoes the last edit; returns the vehicles that it touched, or `None` if there is none.
    pub fn undo(&mut self) -> Option<BTreeSet<ObjectId>> {
        let step = self.done.pop()?;
        for change in &step.changes {
            self.collection.put(change.id, change.before.clone());
        }
        let touched = step.touched();
        self.undone.push(step);
        Some(touched)
    }

    /// Does the last undone edit again; returns the vehicles that it touched, or `None` if there is
    /// none.
    pub fn redo(&mut self) -> Option<BTreeSet<ObjectId>> {
        let step = self.undone.pop()?;
        let touched = step.touched();
        self.apply(step);
        Some(touched)
    }

    fn apply(&mut self, step: Step) {
        for change in &step.changes {
            self.collection.put(change.id, change.after.clone());
        }
        self.done.push(step);
    }

    fn changes(&self, command: CollectionCommand) -> Result<Vec<Change>, CollectionCommandError> {
        match command {
            CollectionCommand::AddVehicles(vehicles) => {
                if !self.collection.takes(vehicles.len()) {
                    return Err(CollectionCommandError::Full);
                }
                let mut last_id = self.collection.last_id();
                let changes = vehicles.into_iter().map(|vehicle| {
                    let id = last_id.map_or(Some(ObjectId::FIRST), ObjectId::next);
                    let id = id.ok_or(CollectionCommandError::Full)?;
                    last_id = Some(id);
                    Ok(self.collection.change(id, Some(Vehicle::new(id, vehicle))))
                });
                changes.collect()
            }
            CollectionCommand::ChangeVehicle(vehicle) => {
                let before = self.known(vehicle.id())?;
                if *before == vehicle {
                    return Ok(Vec::new());
                }
                Ok(vec![self.collection.change(vehicle.id(), Some(vehicle))])
            }
            CollectionCommand::RemoveVehicles(vehicles) => {
                let changes = vehicles.into_iter().map(|id| {
                    self.known(id)?;
                    Ok(self.collection.change(id, None))
                });
                changes.collect()
            }
        }
    }

    fn known(&self, id: ObjectId) -> Result<&Vehicle, CollectionCommandError> {
        let vehicle = self.collection.vehicle(id);
        vehicle.ok_or(CollectionCommandError::UnknownVehicle)
    }
}

#[cfg(test)]
mod tests;
