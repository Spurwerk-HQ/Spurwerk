// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What can be done to the Collection.

use std::collections::BTreeSet;

use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::Vehicle;
use spwk_shared_kernel::api::ObjectId;

/// An edit of the Collection.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CollectionCommand {
    /// Adds vehicles in this order, such as those that the user chose of an import.
    AddVehicles(Vec<NewVehicle>),
    /// Gives the vehicle with this ID these data.
    ChangeVehicle(Vehicle),
    /// Takes vehicles away.
    RemoveVehicles(BTreeSet<ObjectId>),
}

/// What kind of edit a step of the history is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CollectionEdit {
    /// Vehicles were added.
    AddVehicles,
    /// A vehicle changed.
    ChangeVehicle,
    /// Vehicles were taken away.
    RemoveVehicles,
}

/// Why a command changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CollectionCommandError {
    /// The Collection does not hold the vehicle.
    #[error("the Collection does not hold the vehicle")]
    UnknownVehicle,
    /// The Collection cannot hold so many vehicles.
    #[error("the Collection cannot hold so many vehicles")]
    Full,
}

impl CollectionCommand {
    pub(crate) const fn edit(&self) -> CollectionEdit {
        match self {
            Self::AddVehicles(_) => CollectionEdit::AddVehicles,
            Self::ChangeVehicle(_) => CollectionEdit::ChangeVehicle,
            Self::RemoveVehicles(_) => CollectionEdit::RemoveVehicles,
        }
    }
}
