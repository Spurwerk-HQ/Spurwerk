// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Importers of vehicles.

use std::fmt::Debug;

use spwk_ports_component::api::ComponentDescriptor;

use crate::catalogue_importer::ImportError;
use crate::exporter::FileType;
use crate::imported_vehicles::ImportedVehicles;

/// What an importer of vehicles says about itself.
#[derive(Clone, Copy, Debug)]
pub struct VehicleImporterDescriptor {
    /// Its name, its origin and its ID.
    pub component: ComponentDescriptor,
    /// The types of file that it reads.
    pub files: &'static [FileType],
}

/// Reads the vehicles in the files of another program (07 §3.1).
pub trait VehicleImporter: Debug + Send {
    /// What the importer says about itself.
    fn descriptor(&self) -> VehicleImporterDescriptor;

    /// The size in bytes above which [`read`](Self::read) refuses a file.
    fn size_limit(&self) -> u64;

    /// Reads a file; the same bytes always give the same vehicles.
    ///
    /// # Errors
    ///
    /// The error says why nothing of the file can be imported.
    fn read(&self, file: &[u8]) -> Result<ImportedVehicles, ImportError>;
}
