// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window learns about the vehicles in a file of another program (R-IO-17).

use spwk_ports_interchange::api::ImportedVehicles;

/// Vehicles that were read and are not in the Collection yet.
#[derive(Clone, Debug, PartialEq)]
pub struct VehiclePreview {
    /// The name of their file without the extension.
    pub name: String,
    /// The vehicles, with everything that the user has to know.
    pub read: ImportedVehicles,
}
