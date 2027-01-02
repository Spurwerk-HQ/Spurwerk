// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The folder of one Project's versions.

use std::fs;
use std::io::ErrorKind;
use std::time::SystemTime;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::Storage;

use crate::error::AutosaveError;
use crate::ring_file::RingFile;
use crate::ring_file::RingStorage;
use crate::ring_file::SIZE_LIMIT;
use crate::version::Entry;
use crate::version::RingId;
use crate::version::Version;
use crate::version::VersionId;

const RING_FILE: &str = "ring.toml";
const RING_FILE_LIMIT: ByteLimit = ByteLimit::new(SIZE_LIMIT);

/// A ring as it is on the disk.
#[derive(Debug)]
pub(crate) struct Ring {
    pub(crate) id: RingId,
    folder: FileLocation,
    pub(crate) about: RingFile,
    /// The versions from the oldest to the newest.
    entries: Vec<Entry>,
}

impl Ring {
    /// Reads the ring in `folder`, or `None` where this program does not understand it.
    pub(crate) fn read(
        files: &dyn FileService,
        id: RingId,
        folder: FileLocation,
    ) -> Result<Option<Self>, AutosaveError> {
        let Ok(content) = files.read(&folder.join(RING_FILE), RING_FILE_LIMIT) else {
            return Ok(None);
        };
        let Ok(Opened { scope: about, .. }) = RingStorage.read(&content) else {
            return Ok(None);
        };
        let mut entries = Vec::new();
        for entry in fs::read_dir(folder.as_path())? {
            let name = entry?.file_name();
            entries.extend(name.to_str().and_then(Entry::from_file_name));
        }
        entries.sort_unstable();
        Ok(Some(Self {
            id,
            folder,
            about,
            entries,
        }))
    }

    /// Makes an empty ring in `folder`.
    pub(crate) fn create(
        files: &dyn FileService,
        id: RingId,
        folder: FileLocation,
        about: RingFile,
    ) -> Result<Self, AutosaveError> {
        fs::create_dir(folder.as_path())?;
        let ring = Self {
            id,
            folder,
            about,
            entries: Vec::new(),
        };
        ring.write_about(files, &ring.about)?;
        Ok(ring)
    }

    /// Changes what the ring knows about its Project.
    pub(crate) fn change(
        &mut self,
        files: &dyn FileService,
        about: RingFile,
    ) -> Result<(), AutosaveError> {
        if about != self.about {
            self.write_about(files, &about)?;
            self.about = about;
        }
        Ok(())
    }

    fn write_about(&self, files: &dyn FileService, about: &RingFile) -> Result<(), AutosaveError> {
        let content = RingStorage.write(about)?;
        let place = self.folder.join(RING_FILE);
        Ok(files.save(&place, &mut |out| out.write_all(&content))?)
    }

    /// The number that the next version gets.
    pub(crate) fn next_number(&self) -> u64 {
        let last = self.last_number().max(self.about.settled);
        last.saturating_add(1)
    }

    pub(crate) fn last_number(&self) -> u64 {
        self.entries.last().map_or(0, |entry| entry.number)
    }

    /// Whether the newest version holds changes that were neither saved nor given up.
    pub(crate) fn is_unsaved(&self) -> bool {
        self.last_number() > self.about.settled
    }

    /// Adds `content` as the version `number`, which is the newest, and deletes the oldest ones beyond
    /// `size`.
    pub(crate) fn add(
        &mut self,
        files: &dyn FileService,
        content: &[u8],
        (number, time): (u64, SystemTime),
        size: usize,
    ) -> Result<(), AutosaveError> {
        let entry = Entry::new(number, time);
        let place = self.folder.join(&entry.file_name());
        files.save(&place, &mut |out| out.write_all(content))?;
        self.entries.push(entry);
        self.shorten(size)
    }

    /// Deletes the oldest versions beyond `size`.
    pub(crate) fn shorten(&mut self, size: usize) -> Result<(), AutosaveError> {
        while self.entries.len() > size {
            let oldest = self.entries.remove(0);
            match fs::remove_file(self.folder.join(&oldest.file_name()).as_path()) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
                _ => {}
            }
        }
        Ok(())
    }

    /// Where the version with this number is.
    pub(crate) fn place_of(&self, number: u64) -> Option<FileLocation> {
        let mut entries = self.entries.iter();
        let entry = entries.find(|entry| entry.number == number)?;
        Some(self.folder.join(&entry.file_name()))
    }

    pub(crate) fn versions(&self) -> impl Iterator<Item = Version> {
        self.entries.iter().map(|entry| Version {
            id: VersionId {
                ring: self.id,
                number: entry.number,
            },
            name: self.about.name.clone(),
            time: entry.time(),
            is_unsaved: entry.number > self.about.settled,
        })
    }

    /// Deletes the ring with its versions.
    pub(crate) fn delete(self) -> Result<(), AutosaveError> {
        Ok(fs::remove_dir_all(self.folder.as_path())?)
    }
}
