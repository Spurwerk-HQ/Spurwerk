// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user owns.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::Vehicle;
use spwk_rolling_stock::api::VehicleData;
use spwk_shared_kernel::api::ObjectId;

/// Everything that the user owns, whatever Project uses it. A clone shares its vehicles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Collection {
    vehicles: BTreeMap<ObjectId, Arc<Vehicle>>,
    /// The last ID that a vehicle got, whether the Collection still holds it or not.
    last_id: Option<ObjectId>,
}

/// Why something is no Collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum InvalidCollection {
    /// Two vehicles have the same ID.
    #[error("two vehicles have the same ID")]
    RepeatedId,
    /// The ID of a vehicle is above the last one given.
    #[error("the ID of a vehicle is above the last one given")]
    UnknownLastId,
    /// There are more vehicles than a Collection holds.
    #[error("there are too many vehicles")]
    TooMany,
}

/// What an edit makes of one vehicle.
#[derive(Clone, Debug)]
pub(crate) struct Change {
    pub(crate) id: ObjectId,
    pub(crate) before: Option<Arc<Vehicle>>,
    pub(crate) after: Option<Arc<Vehicle>>,
}

impl Collection {
    /// The most vehicles, ten times those of a large collection (A3).
    pub const MOST_VEHICLES: usize = 10_000;

    /// The Collection with these vehicles, where `last_id` is the last ID that a vehicle ever got.
    ///
    /// # Errors
    ///
    /// The error says which rule of a Collection they break.
    pub fn new(
        vehicles: impl IntoIterator<Item = Vehicle>,
        last_id: Option<ObjectId>,
    ) -> Result<Self, InvalidCollection> {
        let mut known = BTreeMap::new();
        for vehicle in vehicles {
            if known.len() == Self::MOST_VEHICLES {
                return Err(InvalidCollection::TooMany);
            }
            if known.insert(vehicle.id(), Arc::new(vehicle)).is_some() {
                return Err(InvalidCollection::RepeatedId);
            }
        }
        if known.keys().next_back().copied() > last_id {
            return Err(InvalidCollection::UnknownLastId);
        }
        Ok(Self {
            vehicles: known,
            last_id,
        })
    }

    /// The vehicles in the order in which they were added.
    pub fn vehicles(&self) -> impl ExactSizeIterator<Item = &Vehicle> {
        self.vehicles.values().map(Arc::as_ref)
    }

    /// The vehicle with this ID.
    #[must_use]
    pub fn vehicle(&self, id: ObjectId) -> Option<&Vehicle> {
        self.vehicles.get(&id).map(Arc::as_ref)
    }

    /// The places in `vehicles` of those that the Collection holds already, told by the texts that
    /// name them.
    ///
    /// Of several vehicles with the same texts, as many count as the Collection holds.
    #[must_use]
    pub fn known_among(&self, vehicles: &[NewVehicle]) -> BTreeSet<usize> {
        let mut held: BTreeMap<_, usize> = BTreeMap::new();
        for vehicle in self.vehicles() {
            *held.entry(naming_texts(vehicle.data())).or_default() += 1;
        }
        let mut known = BTreeSet::new();
        for (place, vehicle) in vehicles.iter().enumerate() {
            let left = held.get_mut(&naming_texts(vehicle.data()));
            if let Some(left) = left.filter(|left| **left > 0) {
                *left -= 1;
                known.insert(place);
            }
        }
        known
    }

    /// The last ID that a vehicle got, which no other vehicle gets.
    #[must_use]
    pub const fn last_id(&self) -> Option<ObjectId> {
        self.last_id
    }

    /// The change that puts `after` in the place of the vehicle `id`.
    pub(crate) fn change(&self, id: ObjectId, after: Option<Vehicle>) -> Change {
        Change {
            id,
            before: self.vehicles.get(&id).cloned(),
            after: after.map(Arc::new),
        }
    }

    /// The changes that turn this Collection into `other`.
    pub(crate) fn changes_to(&self, other: &Self) -> Vec<Change> {
        let ids: BTreeSet<_> = self.vehicles.keys().chain(other.vehicles.keys()).collect();
        let changes = ids.into_iter().map(|id| Change {
            id: *id,
            before: self.vehicles.get(id).cloned(),
            after: other.vehicles.get(id).cloned(),
        });
        changes
            .filter(|change| change.before != change.after)
            .collect()
    }

    /// Never gives an ID up to `last_id` again.
    pub(crate) fn reserve(&mut self, last_id: Option<ObjectId>) {
        self.last_id = self.last_id.max(last_id);
    }

    /// Whether `count` more vehicles have room.
    pub(crate) fn takes(&self, count: usize) -> bool {
        count <= Self::MOST_VEHICLES.saturating_sub(self.vehicles.len())
    }

    /// Puts `vehicle` in its place, or takes the one with this ID away.
    pub(crate) fn put(&mut self, id: ObjectId, vehicle: Option<Arc<Vehicle>>) {
        match vehicle {
            Some(vehicle) => {
                self.vehicles.insert(id, vehicle);
                self.last_id = self.last_id.max(Some(id));
            }
            None => {
                self.vehicles.remove(&id);
            }
        }
    }
}

/// The texts by which the user tells vehicles apart.
fn naming_texts(data: &VehicleData) -> [&str; 5] {
    [
        &data.name,
        &data.manufacturer,
        &data.article_number,
        &data.railway_company,
        &data.road_number,
    ]
}
