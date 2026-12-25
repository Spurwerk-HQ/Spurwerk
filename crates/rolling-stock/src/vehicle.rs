// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Vehicles with their basic data.

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

/// The most characters of a text of one line.
const LONGEST_LINE: usize = 200;
/// The most characters of a note.
const LONGEST_NOTE: usize = 10_000;

/// What is known of a vehicle. An empty text and an absent size are unknown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VehicleData {
    /// Who makes the model.
    pub manufacturer: String,
    /// The number of the model at its manufacturer.
    pub article_number: String,
    /// What the vehicle is called.
    pub name: String,
    /// The railway company whose vehicle the model shows.
    pub railway_company: String,
    /// The number that is written on the vehicle.
    pub road_number: String,
    /// The sizes of the model.
    pub dimensions: Dimensions,
    /// What the user notes about it, in one or more lines.
    pub note: String,
}

/// The sizes of a model.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dimensions {
    /// The length over the buffers, or that of the body if the vehicle has none.
    pub length_over_buffers: Option<Length>,
    /// The length between the coupling points at both ends, which the vehicle takes up in a train.
    pub length_over_couplings: Option<Length>,
    /// The greatest width.
    pub width: Option<Length>,
    /// The distance between the pivots of the bogies, or between the outer axles without bogies.
    pub bogie_distance: Option<Length>,
}

/// Why data describe no vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum VehicleError {
    /// Manufacturer, article number, name, railway company and road number are all empty.
    #[error("nothing tells the vehicle from others")]
    Unnamed,
    /// A text of one line is too long or holds control characters.
    #[error("a text is too long or holds control characters")]
    Text,
    /// The note is too long or holds control characters other than line breaks and tabs.
    #[error("the note is too long or holds control characters")]
    Note,
    /// A size is not above zero or is too large for a model.
    #[error("a size cannot be that of a model")]
    Size,
}

/// A vehicle that has no ID yet.
#[derive(Clone, Debug, PartialEq)]
pub struct NewVehicle(VehicleData);

/// A vehicle in the Collection.
#[derive(Clone, Debug, PartialEq)]
pub struct Vehicle {
    id: ObjectId,
    data: VehicleData,
}

impl VehicleData {
    fn lines(&self) -> [&String; 5] {
        [
            &self.manufacturer,
            &self.article_number,
            &self.name,
            &self.railway_company,
            &self.road_number,
        ]
    }

    fn texts_mut(&mut self) -> [&mut String; 6] {
        [
            &mut self.manufacturer,
            &mut self.article_number,
            &mut self.name,
            &mut self.railway_company,
            &mut self.road_number,
            &mut self.note,
        ]
    }
}

impl Dimensions {
    /// The greatest size, which no model of a common scale reaches.
    pub const LARGEST: Length = Length::from_millimetres(10_000.0);

    /// Whether every known size is that of a model.
    fn are_sane(self) -> bool {
        let known = [
            self.length_over_buffers,
            self.length_over_couplings,
            self.width,
            self.bogie_distance,
        ];
        let mut known = known.into_iter().flatten();
        known.all(|size| size > Length::ZERO && size <= Self::LARGEST)
    }
}

impl NewVehicle {
    /// The vehicle with these data, without the spaces around its texts.
    ///
    /// # Errors
    ///
    /// The error says what cannot be used.
    pub fn new(mut data: VehicleData) -> Result<Self, VehicleError> {
        for text in data.texts_mut() {
            let trimmed = text.trim();
            if trimmed.len() != text.len() {
                *text = trimmed.to_owned();
            }
        }
        let lines = data.lines();
        if lines.iter().all(|line| line.is_empty()) {
            return Err(VehicleError::Unnamed);
        }
        if !lines.iter().all(|line| is_text(line, LONGEST_LINE, &[])) {
            return Err(VehicleError::Text);
        }
        if !is_text(&data.note, LONGEST_NOTE, &['\n', '\r', '\t']) {
            return Err(VehicleError::Note);
        }
        if !data.dimensions.are_sane() {
            return Err(VehicleError::Size);
        }
        Ok(Self(data))
    }

    /// What is known of the vehicle.
    #[must_use]
    pub const fn data(&self) -> &VehicleData {
        &self.0
    }
}

impl Vehicle {
    /// The vehicle with the ID that the Collection gives it.
    #[must_use]
    pub fn new(id: ObjectId, vehicle: NewVehicle) -> Self {
        Self {
            id,
            data: vehicle.0,
        }
    }

    /// The ID, which stays the same for good.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }

    /// What is known of the vehicle.
    #[must_use]
    pub const fn data(&self) -> &VehicleData {
        &self.data
    }
}

/// Whether `text` is short enough and holds no control characters except `allowed`.
fn is_text(text: &str, longest: usize, allowed: &[char]) -> bool {
    text.chars().count() <= longest
        && !text
            .chars()
            .any(|letter| letter.is_control() && !allowed.contains(&letter))
}

#[cfg(test)]
mod tests;
