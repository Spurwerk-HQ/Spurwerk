// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importers of vehicles that this build holds.

use spwk_import_rocrail::api::RocrailImporter;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_interchange::api::VehicleImporter;
use spwk_ports_interchange::api::VehicleImporterDescriptor;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::file_problem::FileProblem;
use crate::importers;

/// The importers in the order in which the user sees them.
#[derive(Debug)]
pub(crate) struct VehicleImporters(Vec<Box<dyn VehicleImporter>>);

impl VehicleImporters {
    /// Every importer of this build.
    pub(crate) fn built_in() -> Self {
        Self(vec![Box::new(RocrailImporter)])
    }

    /// What the importers say about themselves.
    pub(crate) fn descriptors(&self) -> Vec<VehicleImporterDescriptor> {
        self.0.iter().map(|one| one.descriptor()).collect()
    }

    /// Reads the vehicles in `file` with the importer for its extension.
    pub(crate) fn read(
        &self,
        files: &dyn FileService,
        file: &FileLocation,
    ) -> Result<ImportedVehicles, FileProblem> {
        let mut all = self.0.iter();
        let importer = all.find(|one| importers::has_type_of(file, one.descriptor().files));
        let importer = importer.ok_or(ImportError::OtherKind)?;
        let limit = ByteLimit::new(importer.size_limit());
        Ok(importer.read(&files.read(file, limit)?)?)
    }
}
