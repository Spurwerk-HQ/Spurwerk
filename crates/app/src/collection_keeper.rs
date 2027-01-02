// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Collection on the disk with its earlier versions (ADR-0023).

use std::sync::Arc;

use spwk_collection::api::Collection;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_store_collection::api::CollectionProblem;
use spwk_store_collection::api::CollectionStore;
use spwk_ui::api::Autosave;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::VersionKey;

use crate::file_problem::FileProblem;
use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;
use crate::version_keeper::VersionKeeper;

/// The number under which the versions know the only Collection.
const OPENING: u64 = 0;
/// The versions need no name, because all of them are of the Collection.
const NAME: &str = "";

impl Loggable for CollectionProblem {}

/// Something to do with the file of the Collection or its versions.
#[derive(Debug)]
pub(crate) enum CollectionJob {
    /// Writes the state with this number.
    Save(Collection, u64),
    /// Keeps the state with this number, which has unsaved changes, as a version.
    Keep(Collection, u64),
    /// Reads an earlier version.
    ReadVersion(KeptVersion),
    /// The Collection is again as its file holds it.
    Undone,
    /// The unsaved changes of a version are not wanted.
    GiveUp(VersionKey),
    /// Puts the newest version that can be read in the place of the damaged file.
    Recover,
}

/// What became of a job.
#[derive(Debug)]
pub(crate) enum CollectionResult {
    /// The state with this number was written or not.
    Saved(u64, Result<(), FileProblem>),
    /// The state with this number was kept or not.
    Kept(u64, Result<(), FileProblem>),
    /// An earlier version was read or not.
    VersionRead(KeptVersion, Result<Collection, FileProblem>),
    /// The versions follow what was noted.
    Noted,
    /// The damaged file was replaced or not.
    Recovered(Result<RecoveredCollection, FileProblem>),
}

/// What took the place of a damaged file.
#[derive(Debug, Default)]
pub(crate) struct RecoveredCollection {
    pub(crate) collection: Collection,
    /// The version that held it, or `None` if none could be read.
    pub(crate) version: Option<KeptVersion>,
}

/// What the thread finds when it begins.
#[derive(Debug, Default)]
pub(crate) struct FoundCollection {
    /// The Collection as far as it can be read.
    pub(crate) collection: Collection,
    /// Why it can only be read.
    pub(crate) problem: Option<CollectionProblem>,
}

/// Where the Collection and its versions are kept, as far as the folders can be used.
#[derive(Debug, Default)]
pub(crate) struct CollectionFolders {
    /// Holds the Collection.
    pub(crate) file: Option<FileLocation>,
    /// Holds its earlier versions.
    pub(crate) versions: Option<FileLocation>,
}

/// Reads and writes the Collection.
pub(crate) struct CollectionKeeper<'a> {
    files: &'a dyn FileService,
    log: &'a Logger,
    /// `None` if the data root has no folder for the Collection.
    store: Option<CollectionStore>,
    versions: VersionKeeper<'a>,
}

impl<'a> CollectionKeeper<'a> {
    /// Reads the Collection in `folders` for the program in `app_version`.
    pub(crate) fn open(
        files: &'a dyn FileService,
        log: &'a Logger,
        folders: CollectionFolders,
        app_version: &'static str,
    ) -> (Self, FoundCollection) {
        let mut versions = VersionKeeper::open(files, log, folders.versions);
        let opened = folders
            .file
            .map(|folder| CollectionStore::open(files, &folder, app_version));
        let (store, found) = opened.map_or_else(Default::default, |opened| {
            let found = FoundCollection {
                collection: opened.collection,
                problem: opened.problem,
            };
            (Some(opened.store), found)
        });
        if let Some(store) = &store {
            versions.opened(OPENING, store.location());
        }
        if let Some(problem) = &found.problem {
            let event = Event::warning("collection", "the Collection can only be read");
            log.record(event.with_cause(problem));
        }
        let keeper = Self {
            files,
            log,
            store,
            versions,
        };
        (keeper, found)
    }

    /// Every version, the newest first.
    pub(crate) fn versions(&self) -> Arc<[KeptVersion]> {
        self.versions.versions()
    }

    pub(crate) fn set(&mut self, autosave: Autosave) {
        self.versions.set(autosave);
    }

    /// Notes that the program ends with the changes saved or not wanted.
    pub(crate) fn leave(&mut self) {
        self.versions.leave(OPENING);
    }

    pub(crate) fn run(&mut self, job: CollectionJob) -> CollectionResult {
        match job {
            CollectionJob::Save(collection, state) => {
                let saved = self.save(&collection);
                self.note("not saved", saved.as_ref().err());
                CollectionResult::Saved(state, saved)
            }
            CollectionJob::Keep(collection, state) => {
                let kept = self.keep(&collection);
                self.note("no version kept", kept.as_ref().err());
                CollectionResult::Kept(state, kept)
            }
            CollectionJob::ReadVersion(version) => {
                let read = self.read_version(version.key);
                self.note("earlier version not opened", read.as_ref().err());
                if read.is_ok() {
                    self.versions.opened_version(OPENING, version.key);
                }
                CollectionResult::VersionRead(version, read)
            }
            CollectionJob::Undone => {
                self.versions.undone(OPENING);
                CollectionResult::Noted
            }
            CollectionJob::GiveUp(version) => {
                self.versions.give_up(version);
                CollectionResult::Noted
            }
            CollectionJob::Recover => {
                let recovered = self.recover();
                self.note("damaged file not replaced", recovered.as_ref().err());
                CollectionResult::Recovered(recovered)
            }
        }
    }

    fn recover(&mut self) -> Result<RecoveredCollection, FileProblem> {
        let versions = self.versions();
        let mut readable = versions.iter().filter_map(|version| {
            let read = self.read_version(version.key);
            self.note("earlier version not opened", read.as_ref().err());
            let version = Some(version.clone());
            read.ok().map(|collection| RecoveredCollection {
                collection,
                version,
            })
        });
        let recovered = readable.next().unwrap_or_default();
        let store = self.store.as_mut().ok_or(FileError::NotFound)?;
        store.replace_damaged(self.files, &recovered.collection)?;
        // The damaged content is no version that anybody could open.
        let place = (OPENING, store.location());
        self.versions.saved(place, NAME, None);
        Ok(recovered)
    }

    fn save(&mut self, collection: &Collection) -> Result<(), FileProblem> {
        let store = self.store.as_mut().ok_or(FileError::NotFound)?;
        let replaced = store.save(self.files, collection)?;
        let place = (OPENING, store.location());
        self.versions.saved(place, NAME, replaced.as_deref());
        Ok(())
    }

    fn keep(&mut self, collection: &Collection) -> Result<(), FileProblem> {
        let store = self.store.as_mut().ok_or(FileError::NotFound)?;
        let content = store.version(collection)?;
        let file = Some(store.location());
        Ok(self.versions.keep(OPENING, file, Some(NAME), &content)?)
    }

    fn read_version(&self, version: VersionKey) -> Result<Collection, FileProblem> {
        let store = self.store.as_ref().ok_or(FileError::NotFound)?;
        let content = self.versions.read(version, store.limit())?;
        Ok(store.read_version(&content)?)
    }

    fn note(&self, message: &'static str, problem: Option<&FileProblem>) {
        if let Some(problem) = problem {
            let event = Event::warning("collection", message);
            self.log.record(event.with_cause(problem));
        }
    }
}
