// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The earlier versions of the open Project and of all others (R-NF-7).

use std::sync::Arc;
use std::time::SystemTime;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_store_autosave::api::AutosaveError;
use spwk_store_autosave::api::AutosaveStore;
use spwk_store_autosave::api::Reason;
use spwk_store_autosave::api::RingId;
use spwk_store_autosave::api::Version;
use spwk_store_autosave::api::VersionId;
use spwk_ui::api::Autosave;
use spwk_ui::api::AutosaveSwitch;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::VersionKey;

use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;

impl Loggable for AutosaveError {}

/// Keeps versions of the open Project and knows those of all Projects.
pub(crate) struct VersionKeeper<'a> {
    files: &'a dyn FileService,
    log: &'a Logger,
    /// `None` if the data root has no folder for versions.
    store: Option<AutosaveStore>,
    autosave: Autosave,
    current: Option<Current>,
}

/// The ring of the open Project.
#[derive(Clone, Copy, Debug)]
struct Current {
    ring: RingId,
    /// Whether the ring holds unsaved changes of the open Project, not only of one before.
    has_changes: bool,
}

impl<'a> VersionKeeper<'a> {
    /// Reads the versions in `folder`.
    pub(crate) fn open(
        files: &'a dyn FileService,
        log: &'a Logger,
        folder: Option<FileLocation>,
    ) -> Self {
        let store = folder.map(|folder| AutosaveStore::open(files, folder));
        let keeper = Self {
            files,
            log,
            store: None,
            autosave: Autosave::default(),
            current: None,
        };
        let store = store.and_then(|store| keeper.noted(store));
        Self { store, ..keeper }
    }

    pub(crate) fn set(&mut self, autosave: Autosave) {
        self.autosave = autosave;
        let size = self.size();
        let shortened = self.store.as_mut().map(|store| store.shorten(size));
        self.note(shortened);
    }

    /// Every version, the newest first.
    pub(crate) fn versions(&self) -> Arc<[KeptVersion]> {
        let versions = self.store.as_ref().map(AutosaveStore::versions);
        let versions = versions.unwrap_or_default().into_iter();
        versions.map(kept_version).collect()
    }

    /// Notes that the Project in `file` took the place of another.
    pub(crate) fn opened(&mut self, file: &FileLocation) {
        self.leave();
        let store = self.store.as_ref();
        let ring = store.and_then(|store| store.ring_of(self.files, file));
        self.current = ring.map(|ring| Current {
            ring,
            has_changes: false,
        });
    }

    /// Notes that an earlier version took the place of the open Project. Unsaved changes stay unsaved
    /// until the Project is saved or given up again.
    pub(crate) fn opened_version(&mut self, key: VersionKey) {
        self.leave();
        let ring = RingId::new(key.project);
        let store = self.store.as_ref();
        self.current = store
            .is_some_and(|store| store.is_unsaved(ring))
            .then_some(Current {
                ring,
                has_changes: true,
            });
    }

    /// Notes that the open Project is put away, with its changes saved or not wanted.
    pub(crate) fn leave(&mut self) {
        let current = self.current.take();
        if let Some(current) = current.filter(|current| current.has_changes) {
            self.settle(current.ring);
        }
    }

    /// Notes that the open Project is again as its file holds it.
    pub(crate) fn undone(&mut self) {
        let file_ring = self.current.filter(|current| {
            let store = self.store.as_ref();
            store.is_some_and(|store| store.has_file(current.ring))
        });
        self.leave();
        self.current = file_ring.map(|current| Current {
            has_changes: false,
            ..current
        });
    }

    /// Notes that the unsaved changes of a version are not wanted.
    pub(crate) fn give_up(&mut self, key: VersionKey) {
        self.settle(RingId::new(key.project));
    }

    /// Keeps the open Project, which has unsaved changes.
    pub(crate) fn keep(
        &mut self,
        file: Option<&FileLocation>,
        name: Option<&str>,
        content: &[u8],
    ) -> Result<(), AutosaveError> {
        let size = self.size();
        let store = self.store.as_mut().ok_or(AutosaveError::Unknown)?;
        let ring = match self.current {
            Some(current) => current.ring,
            None => store.begin(self.files, name.unwrap_or_default(), file)?,
        };
        self.current = Some(Current {
            ring,
            has_changes: true,
        });
        let place = (SystemTime::now(), size);
        store.keep(self.files, ring, content, Reason::Unsaved, place)
    }

    /// Notes that the open Project is saved as `file`, which held `replaced` before.
    pub(crate) fn saved(&mut self, file: &FileLocation, name: &str, replaced: Option<&[u8]>) {
        let taken = self.take_ring_of(file, name, replaced.is_some());
        self.current = self.noted(taken).flatten().map(|ring| Current {
            ring,
            has_changes: false,
        });
        let Some(Current { ring, .. }) = self.current else {
            return;
        };
        let place = (SystemTime::now(), self.size());
        let (files, is_on) = (self.files, self.autosave.switch == AutosaveSwitch::On);
        let kept = self
            .store
            .as_mut()
            .map(|store| match replaced.filter(|_| is_on) {
                Some(replaced) => store.keep(files, ring, replaced, Reason::Replaced, place),
                None => store.settle(files, ring),
            });
        self.note(kept);
    }

    /// Finds the ring of `file`: its own one, that of the open Project if it had no file yet, or a new
    /// one if there is something to keep.
    fn take_ring_of(
        &mut self,
        file: &FileLocation,
        name: &str,
        has_replaced: bool,
    ) -> Result<Option<RingId>, AutosaveError> {
        let Some(store) = self.store.as_mut() else {
            return Ok(None);
        };
        let own = store.ring_of(self.files, file);
        let current = self.current.map(|current| current.ring);
        if own.is_some() && own == current {
            return Ok(own);
        }
        if own.is_none()
            && let Some(ring) = current.filter(|ring| !store.has_file(*ring))
        {
            store.assign(self.files, ring, name, file)?;
            return Ok(Some(ring));
        }
        self.leave();
        let is_kept = has_replaced && self.autosave.switch == AutosaveSwitch::On;
        match (own, self.store.as_mut()) {
            (None, Some(store)) if is_kept => store.begin(self.files, name, Some(file)).map(Some),
            _ => Ok(own),
        }
    }

    /// Reads a version that is no larger than `limit`.
    pub(crate) fn read(&self, key: VersionKey, limit: ByteLimit) -> Result<Vec<u8>, AutosaveError> {
        let store = self.store.as_ref().ok_or(AutosaveError::Unknown)?;
        let id = VersionId {
            ring: RingId::new(key.project),
            number: key.number,
        };
        store.read(self.files, id, limit)
    }

    fn size(&self) -> usize {
        self.autosave.versions.get().into()
    }

    fn settle(&mut self, ring: RingId) {
        let settled = self
            .store
            .as_mut()
            .map(|store| store.settle(self.files, ring));
        self.note(settled);
    }

    fn note(&self, result: Option<Result<(), AutosaveError>>) {
        if let Some(result) = result {
            self.noted(result);
        }
    }

    /// Logs an error that only costs earlier versions, and goes on without the value.
    fn noted<T>(&self, result: Result<T, AutosaveError>) -> Option<T> {
        result
            .inspect_err(|error| {
                let event = Event::warning("autosave", "earlier versions not kept in order");
                self.log.record(event.with_cause(error));
            })
            .ok()
    }
}

fn kept_version(version: Version) -> KeptVersion {
    KeptVersion {
        key: VersionKey {
            project: version.id.ring.number(),
            number: version.id.number,
        },
        name: Some(version.name).filter(|name| !name.is_empty()),
        time: version.time,
        is_unsaved: version.is_unsaved,
    }
}
