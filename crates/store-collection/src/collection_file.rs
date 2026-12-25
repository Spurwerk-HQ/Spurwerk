// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The whole file of a Collection.

use spwk_collection::api::Collection;
use spwk_format_container::api::Container;
use spwk_format_container::api::History;
use spwk_format_container::api::Manifest as ContainerManifest;
use spwk_format_container::api::PartKind;
use spwk_ports_storage::api::MAX_ARCHIVE_BYTES;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::PartName;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;

use crate::manifest::Manifest;
use crate::vehicles_part;
use crate::vehicles_part::VehiclesPart;

/// The vehicles and how their part came to its present schema version.
pub(crate) const VEHICLES: PartKind = PartKind {
    name: PartName::new("vehicles"),
    history: History::new(&[]),
};

/// The file of a Collection with what its next version can take over from the last one.
#[derive(Debug)]
pub struct CollectionFile(Container);

impl CollectionFile {
    /// The file of a new Collection, written by the program in `app_version`.
    #[must_use]
    pub fn new(app_version: &'static str) -> Self {
        Self(Container::new(app_version, vec![VEHICLES]))
    }

    /// The version of the program that writes the file.
    pub(crate) const fn app_version(&self) -> &'static str {
        self.0.app_version()
    }
}

impl Storage for CollectionFile {
    type Scope = Collection;

    fn size_limit(&self) -> u64 {
        MAX_ARCHIVE_BYTES as u64
    }

    fn read(&mut self, file: &[u8]) -> Result<Opened<Collection>, ReadError> {
        let opened = self.0.open::<Manifest>(file)?;
        let mut reports = Vec::new();
        let vehicles = opened
            .contents
            .read_part(VEHICLES.name, &mut reports, vehicles_part::read);
        let access = opened.access(reports);
        self.0 = opened.container;
        Ok(Opened {
            scope: vehicles.unwrap_or_default(),
            access,
        })
    }

    fn write(&mut self, collection: &Collection) -> Result<Vec<u8>, WriteError> {
        let vehicles = serde_json::to_vec(&VehiclesPart::from(collection));
        self.0
            .store(vec![vehicles.or(Err(WriteError::Unwritable))?])?;
        let manifest = Manifest {
            format: Manifest::FORMAT.to_owned(),
            container_version: Manifest::CONTAINER_VERSION,
            app_version: self.0.app_version().to_owned(),
            parts: self.0.parts(),
        };
        self.0.write(&manifest, &[])
    }
}

/// The version of the whole file, which rises with that of its archive and that of any part.
#[must_use]
pub fn schema_version() -> u32 {
    const ARCHIVE_CHANGES: u32 = Manifest::CONTAINER_VERSION - 1;
    VEHICLES.history.version().saturating_add(ARCHIVE_CHANGES)
}

/// The file that holds this manifest and the part `vehicles` as they are, or `None` if a bound
/// forbids it.
#[cfg(any(test, feature = "fuzzing"))]
#[must_use]
pub fn file_of(manifest: &[u8], vehicles: &[u8]) -> Option<Vec<u8>> {
    spwk_format_container::api::file_of(manifest, &[(VEHICLES, vehicles)], &[])
}

#[cfg(test)]
mod tests;
