// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

/// What kind of vehicle a model stands for.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum VehicleKind {
    /// A diesel locomotive or railcar.
    Diesel,
    /// A steam locomotive.
    Steam,
    /// An electric locomotive or railcar.
    Electric,
    /// A goods wagon.
    Freight,
    /// A passenger coach.
    Passenger,
    /// A vehicle for track maintenance.
    Maintenance,
    /// Any other vehicle.
    Other,
}

/// A vehicle model with its measures on the layout.
///
/// A text is empty where the file gives none.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleModel {
    /// The manufacturer.
    pub brand: String,
    /// The vehicle the model stands for.
    pub prototype: String,
    /// The description.
    pub name: String,
    /// The article number.
    pub number: String,
    /// The railway company.
    pub railway: String,
    /// The short mark of the owner on the vehicle.
    pub reporting_mark: String,
    /// The number on the vehicle.
    pub vehicle_number: String,
    /// The kind; `None` for a code the importer does not know.
    pub kind: Option<VehicleKind>,
    /// The length of the body.
    pub length_mm: f64,
    /// The width of the body.
    pub width_mm: f64,
    /// The distance of the bogie centres; `None` where the file says 0.
    pub bogie_distance_mm: Option<f64>,
    /// The length over couplers.
    pub coupled_length_mm: f64,
}

/// A day.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CalendarDate {
    /// The year.
    pub year: u16,
    /// The month, from 1.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
}

/// A vehicle the user owns, as a candidate for the Collection.
///
/// It is no part of a Project and enters the Collection only when the user chooses it.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnedVehicle {
    /// The line in the layout file.
    pub line: usize,
    /// The name of its scale.
    pub scale_name: String,
    /// The model.
    pub model: VehicleModel,
    /// What the user paid, in a currency the file does not name.
    pub purchase_price: Option<f64>,
    /// Its present value, in the same currency.
    pub value: Option<f64>,
    /// The condition the user set, as the number in the file; 100 is the highest seen.
    pub condition: Option<u32>,
    /// When it was bought.
    pub purchased: Option<CalendarDate>,
    /// When it was last serviced.
    pub serviced: Option<CalendarDate>,
    /// The user's note.
    pub note: Option<String>,
}
