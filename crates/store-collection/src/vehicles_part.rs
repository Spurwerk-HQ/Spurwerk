// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `vehicles`.

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use spwk_collection::api::Collection;
use spwk_collection::api::InvalidCollection;
use spwk_format_container::api::bounded_list;
use spwk_rolling_stock::api::Dimensions;
use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::Vehicle;
use spwk_rolling_stock::api::VehicleData;
use spwk_rolling_stock::api::VehicleError;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

/// The vehicles of the Collection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct VehiclesPart {
    /// The greatest ID that a vehicle ever got, also one that is gone. Without it none got one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_id: Option<Id>,
    /// The vehicles.
    #[serde(deserialize_with = "up_to_the_most")]
    #[cfg_attr(test, schemars(length(max = 10_000)))]
    vehicles: Vec<VehicleValue>,
}

/// The ID of a vehicle, from 1 to 2^53 - 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
struct Id(#[cfg_attr(test, schemars(range(min = 1, max = 9_007_199_254_740_991_u64)))] u64);

/// A text of one line without control characters, U+2028, U+2029 and characters with the Unicode
/// property `Bidi_Control`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
struct Line(#[cfg_attr(test, schemars(length(max = 200)))] String);

/// A size of a model, above 0.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
struct Size(#[cfg_attr(test, schemars(range(max = 10_000), extend("exclusiveMinimum" = 0)))] f64);

/// A vehicle. What is left out is not known.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct VehicleValue {
    /// Tells the vehicle from every other one that the Collection ever held.
    id: Id,
    /// Who makes the model.
    #[serde(default, skip_serializing_if = "Line::is_empty")]
    manufacturer: Line,
    /// The number of the model at its manufacturer.
    #[serde(default, skip_serializing_if = "Line::is_empty")]
    article_number: Line,
    /// What the vehicle is called.
    #[serde(default, skip_serializing_if = "Line::is_empty")]
    name: Line,
    /// The railway company whose vehicle the model shows.
    #[serde(default, skip_serializing_if = "Line::is_empty")]
    railway_company: Line,
    /// The number that is written on the vehicle.
    #[serde(default, skip_serializing_if = "Line::is_empty")]
    road_number: Line,
    /// The length over the buffers, or that of the body if the vehicle has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    length_over_buffers_mm: Option<Size>,
    /// The length between the coupling points at both ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    length_over_couplings_mm: Option<Size>,
    /// The greatest width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    width_mm: Option<Size>,
    /// The distance between the pivots of the bogies, or between the outer axles without bogies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bogie_distance_mm: Option<Size>,
    /// What the user notes about it, with line breaks and tabs.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[cfg_attr(test, schemars(length(max = 10_000)))]
    note: String,
}

/// Why a part describes no Collection.
#[derive(Debug, thiserror::Error)]
pub(crate) enum InvalidPart {
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("an ID is out of range")]
    Id,
    #[error(transparent)]
    Vehicle(#[from] VehicleError),
    #[error(transparent)]
    Collection(#[from] InvalidCollection),
}

/// The vehicles of the JSON of the part.
pub(crate) fn read(json: &[u8]) -> Result<Collection, InvalidPart> {
    serde_json::from_slice::<VehiclesPart>(json)?.try_into()
}

/// Reads no more vehicles than a Collection holds.
fn up_to_the_most<'de, D: Deserializer<'de>>(vehicles: D) -> Result<Vec<VehicleValue>, D::Error> {
    bounded_list(vehicles, Collection::MOST_VEHICLES)
}

impl Line {
    const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<&String> for Line {
    fn from(text: &String) -> Self {
        Self(text.clone())
    }
}

impl From<ObjectId> for Id {
    fn from(id: ObjectId) -> Self {
        Self(id.number())
    }
}

impl TryFrom<Id> for ObjectId {
    type Error = InvalidPart;

    fn try_from(id: Id) -> Result<Self, InvalidPart> {
        Self::new(id.0).ok_or(InvalidPart::Id)
    }
}

impl From<Length> for Size {
    fn from(length: Length) -> Self {
        Self(length.millimetres())
    }
}

impl From<Size> for Length {
    fn from(size: Size) -> Self {
        Self::from_millimetres(size.0)
    }
}

impl From<&Collection> for VehiclesPart {
    fn from(collection: &Collection) -> Self {
        Self {
            last_id: collection.last_id().map(Id::from),
            vehicles: collection.vehicles().map(VehicleValue::from).collect(),
        }
    }
}

impl TryFrom<VehiclesPart> for Collection {
    type Error = InvalidPart;

    fn try_from(part: VehiclesPart) -> Result<Self, InvalidPart> {
        let vehicles = part.vehicles.into_iter().map(Vehicle::try_from);
        let vehicles = vehicles.collect::<Result<Vec<_>, _>>()?;
        let last_id = part.last_id.map(ObjectId::try_from).transpose()?;
        Ok(Self::new(vehicles, last_id)?)
    }
}

impl From<&Vehicle> for VehicleValue {
    fn from(vehicle: &Vehicle) -> Self {
        let data = vehicle.data();
        let sizes = data.dimensions;
        Self {
            id: vehicle.id().into(),
            manufacturer: (&data.manufacturer).into(),
            article_number: (&data.article_number).into(),
            name: (&data.name).into(),
            railway_company: (&data.railway_company).into(),
            road_number: (&data.road_number).into(),
            length_over_buffers_mm: sizes.length_over_buffers.map(Size::from),
            length_over_couplings_mm: sizes.length_over_couplings.map(Size::from),
            width_mm: sizes.width.map(Size::from),
            bogie_distance_mm: sizes.bogie_distance.map(Size::from),
            note: data.note.clone(),
        }
    }
}

impl TryFrom<VehicleValue> for Vehicle {
    type Error = InvalidPart;

    fn try_from(value: VehicleValue) -> Result<Self, InvalidPart> {
        let vehicle = NewVehicle::new(VehicleData {
            manufacturer: value.manufacturer.0,
            article_number: value.article_number.0,
            name: value.name.0,
            railway_company: value.railway_company.0,
            road_number: value.road_number.0,
            dimensions: Dimensions {
                length_over_buffers: value.length_over_buffers_mm.map(Length::from),
                length_over_couplings: value.length_over_couplings_mm.map(Length::from),
                width: value.width_mm.map(Length::from),
                bogie_distance: value.bogie_distance_mm.map(Length::from),
            },
            note: value.note,
        })?;
        Ok(Self::new(value.id.try_into()?, vehicle))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_more_vehicles_are_read_than_a_collection_holds() {
        let read = |count: usize| {
            let vehicles = (1..=count).map(|id| format!("{{\"id\":{id},\"name\":\"A\"}}"));
            let vehicles: Vec<_> = vehicles.collect();
            let part = format!(
                "{{\"lastId\":{count},\"vehicles\":[{}]}}",
                vehicles.join(",")
            );
            read(part.as_bytes()).map(|collection| collection.vehicles().len())
        };
        assert!(matches!(read(10_000), Ok(10_000)));
        assert!(matches!(read(10_001), Err(InvalidPart::Json(_))));
    }
}
