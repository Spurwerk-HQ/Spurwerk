// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What an importer finds in a file with vehicles.

use std::collections::BTreeMap;

use spwk_collection::api::Collection;
use spwk_rolling_stock::api::NewVehicle;
use spwk_shared_kernel::api::Length;

/// The vehicles of a file, and what else it holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportedVehicles {
    /// The vehicles in the order of the file.
    pub vehicles: Vec<ImportedVehicle>,
    /// What the user has to know, in the order of the file.
    pub problems: Vec<VehicleProblem>,
    /// How often the file has something that Spurwerk has no place for yet.
    pub unused: BTreeMap<UnusedPart, usize>,
}

impl ImportedVehicles {
    /// The most vehicles that are read, as many as a Collection takes.
    pub const MOST_VEHICLES: usize = Collection::MOST_VEHICLES;
}

/// A vehicle of a file.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedVehicle {
    /// The line where the file describes it, from 1.
    pub line: usize,
    /// What is known of it.
    pub vehicle: NewVehicle,
}

/// Something in the file that the user has to know.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleProblem {
    /// The line in the file, from 1; `None` if it concerns the whole file.
    pub line: Option<usize>,
    /// What it is.
    pub kind: VehicleProblemKind,
}

/// What is wrong or missing.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum VehicleProblemKind {
    /// The file ends too early.
    CutOff,
    /// The file holds no vehicle.
    NoVehicles,
    /// The entry names no vehicle, or with a text that is too long, and is left out.
    Unusable,
    /// The entry gives this length, which no model has. The vehicle comes without a length.
    OddLength(Length),
    /// Entries of this kind, which the importer does not know, are left out.
    UnknownKind(String),
}

/// A part of the plan of a control program that Spurwerk has no place for yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum UnusedPart {
    /// The symbols, texts and levels of the control panel.
    Panel,
    /// Blocks and groups of blocks.
    Blocks,
    /// Turnouts, crossings and turntables with their addresses.
    Turnouts,
    /// Signals.
    Signals,
    /// Sensors.
    Sensors,
    /// Lights and other outputs.
    Outputs,
    /// Routes.
    Routes,
    /// Timetables, tours and waybills.
    Schedules,
    /// Actions, conditions and variables.
    Actions,
    /// Command stations, boosters and accessory decoders.
    Devices,
    /// The files of a layout of modules.
    Modules,
    /// Trains.
    Trains,
    /// Decoder addresses of vehicles.
    Addresses,
    /// Names of the functions of vehicles.
    Functions,
    /// Values of decoder variables.
    DecoderValues,
    /// Speeds and braking of vehicles.
    Speeds,
    /// Pictures of vehicles.
    Pictures,
    /// Other data of vehicles, such as their owner, their weight and their maintenance.
    VehicleData,
    /// Vehicles beyond [`ImportedVehicles::MOST_VEHICLES`].
    MoreVehicles,
}
