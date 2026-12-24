// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! All rings of a data root.

use std::cmp::Reverse;
use std::fs;
use std::time::SystemTime;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::AutosaveError;
use crate::ring::Ring;
use crate::ring_file::RingFile;
use crate::version::RingId;
use crate::version::Version;
use crate::version::VersionId;

/// Why a version is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// It holds changes that no file holds.
    Unsaved,
    /// A save replaced it.
    Replaced,
}

/// The rings of a data root, each a folder named by a number.
#[derive(Debug)]
pub struct AutosaveStore {
    folder: FileLocation,
    rings: Vec<Ring>,
    /// The greatest number among the folders, also of those that this program does not understand.
    last_id: u64,
}

impl AutosaveStore {
    /// Reads what rings `folder` holds. A ring that this program does not understand stays as it is.
    ///
    /// # Errors
    ///
    /// Returns [`AutosaveError`] when `folder` cannot be read.
    pub fn open(files: &dyn FileService, folder: FileLocation) -> Result<Self, AutosaveError> {
        let mut last_id = 0;
        let mut rings = Vec::new();
        for entry in fs::read_dir(folder.as_path())? {
            let entry = entry?;
            let name = entry.file_name();
            let id = name.to_str().and_then(|name| name.parse().ok());
            let Some(id) = id.filter(|_| entry.path().is_dir()) else {
                continue;
            };
            last_id = last_id.max(id);
            let place = FileLocation::new(entry.path());
            rings.extend(Ring::read(files, RingId(id), place)?);
        }
        Ok(Self {
            folder,
            rings,
            last_id,
        })
    }

    /// Every version, the newest first.
    #[must_use]
    pub fn versions(&self) -> Vec<Version> {
        let mut versions: Vec<_> = self.rings.iter().flat_map(Ring::versions).collect();
        versions.sort_by_key(|version| Reverse((version.time, version.id)));
        versions
    }

    /// The ring of the Project in `file`.
    #[must_use]
    pub fn ring_of(&self, files: &dyn FileService, file: &FileLocation) -> Option<RingId> {
        let mut rings = self.rings.iter();
        let ring = rings.find(|ring| {
            let known = ring.about.file.as_ref();
            known.is_some_and(|known| known == file || files.is_same_file(known, file))
        });
        ring.map(|ring| ring.id)
    }

    /// Begins an empty ring for a Project called `name`.
    ///
    /// # Errors
    ///
    /// Returns [`AutosaveError`] when the disk does not take it.
    pub fn begin(
        &mut self,
        files: &dyn FileService,
        name: &str,
        file: Option<&FileLocation>,
    ) -> Result<RingId, AutosaveError> {
        self.last_id = self.last_id.saturating_add(1);
        let id = RingId(self.last_id);
        let about = RingFile {
            name: name.to_owned(),
            file: file.cloned(),
            settled: 0,
        };
        let folder = self.folder.join(&self.last_id.to_string());
        self.rings.push(Ring::create(files, id, folder, about)?);
        Ok(id)
    }

    /// Whether the Project of the ring has a file.
    #[must_use]
    pub fn has_file(&self, ring: RingId) -> bool {
        let mut rings = self.rings.iter();
        rings.any(|one| one.id == ring && one.about.file.is_some())
    }

    /// Notes the file and the name of a Project that had no file.
    ///
    /// # Errors
    ///
    /// Returns [`AutosaveError`] when there is no such ring or the disk does not take it.
    pub fn assign(
        &mut self,
        files: &dyn FileService,
        ring: RingId,
        name: &str,
        file: &FileLocation,
    ) -> Result<(), AutosaveError> {
        let ring = self.ring(ring)?;
        let about = RingFile {
            name: name.to_owned(),
            file: Some(file.clone()),
            settled: ring.about.settled,
        };
        ring.change(files, about)
    }

    /// Keeps `content` as the newest version of a ring that holds up to `size` of them.
    ///
    /// # Errors
    ///
    /// Returns [`AutosaveError`] when there is no such ring or the disk does not take it. The versions
    /// before stay.
    pub fn keep(
        &mut self,
        files: &dyn FileService,
        ring: RingId,
        content: &[u8],
        reason: Reason,
        (time, size): (SystemTime, usize),
    ) -> Result<(), AutosaveError> {
        let ring = self.ring(ring)?;
        let number = ring.next_number();
        if reason == Reason::Replaced {
            // Comes first, so that a crash never makes a replaced state look like unsaved changes.
            let about = RingFile {
                settled: number,
                ..ring.about.clone()
            };
            ring.change(files, about)?;
        }
        ring.add(files, content, (number, time), size)
    }

    /// Notes that no changes are open any more: they are saved or given up. A ring without a file
    /// goes with its versions, because its Project is gone.
    ///
    /// # Errors
    ///
    /// Returns [`AutosaveError`] when there is no such ring or the disk does not take it.
    pub fn settle(&mut self, files: &dyn FileService, id: RingId) -> Result<(), AutosaveError> {
        let ring = self.ring(id)?;
        if ring.about.file.is_some() {
            let about = RingFile {
                settled: ring.about.settled.max(ring.last_number()),
                ..ring.about.clone()
            };
            return ring.change(files, about);
        }
        let place = self.rings.iter().position(|ring| ring.id == id);
        let place = place.ok_or(AutosaveError::Unknown)?;
        self.rings.swap_remove(place).delete()
    }

    /// Whether the ring holds changes that were neither saved nor given up.
    #[must_use]
    pub fn is_unsaved(&self, ring: RingId) -> bool {
        let mut rings = self.rings.iter();
        rings.any(|one| one.id == ring && one.is_unsaved())
    }

    /// Deletes the oldest versions of every ring beyond `size`.
    ///
    /// # Errors
    ///
    /// Returns [`AutosaveError`] when a version cannot be deleted.
    pub fn shorten(&mut self, size: usize) -> Result<(), AutosaveError> {
        self.rings
            .iter_mut()
            .try_for_each(|ring| ring.shorten(size))
    }

    /// Reads a version that is no larger than `limit`.
    ///
    /// # Errors
    ///
    /// Returns [`AutosaveError`] when there is no such version or it cannot be read.
    pub fn read(
        &self,
        files: &dyn FileService,
        version: VersionId,
        limit: ByteLimit,
    ) -> Result<Vec<u8>, AutosaveError> {
        let mut rings = self.rings.iter();
        let ring = rings.find(|ring| ring.id == version.ring);
        let place = ring.and_then(|ring| ring.place_of(version.number));
        Ok(files.read(&place.ok_or(AutosaveError::Unknown)?, limit)?)
    }

    fn ring(&mut self, id: RingId) -> Result<&mut Ring, AutosaveError> {
        let mut rings = self.rings.iter_mut();
        rings
            .find(|ring| ring.id == id)
            .ok_or(AutosaveError::Unknown)
    }
}

#[cfg(test)]
mod tests;
