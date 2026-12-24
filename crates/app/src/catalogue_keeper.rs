// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Catalogue on the disk and the imports into it (ADR-0054 rule 10).

use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::DataSetId;
use spwk_catalogue::api::ImportedSet;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_store_catalogue::api::CatalogueError;
use spwk_store_catalogue::api::CatalogueStore;
use spwk_store_catalogue::api::UnreadSet;

use crate::importers::Importers;
use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;
use crate::project_files::FileProblem;

impl Loggable for CatalogueError {}
impl Loggable for FileError {}

/// A change of the Catalogue that the user wants.
#[derive(Clone, Debug)]
pub(crate) enum CatalogueChange {
    Import(Arc<ImportedSet>),
    Remove(DataSetId),
}

/// Reads and changes the Catalogue of the user.
pub(crate) struct CatalogueKeeper<'a> {
    files: &'a dyn FileService,
    importers: Importers,
    /// `None` if the data root has no folder for the Catalogue.
    store: Option<CatalogueStore>,
}

impl<'a> CatalogueKeeper<'a> {
    /// Reads the Catalogue in `folder`; also returns the number of files that cannot be used.
    pub(crate) fn open(
        files: &'a dyn FileService,
        log: &Logger,
        importers: Importers,
        folder: Option<FileLocation>,
    ) -> (Self, usize) {
        let opened = folder.map(|folder| CatalogueStore::open(files, folder));
        let (store, unread) = match opened {
            None => (None, 0),
            Some(Ok((store, unread))) => {
                for problem in &unread {
                    log.record(event(*problem));
                }
                (Some(store), unread.len())
            }
            Some(Err(error)) => {
                let event = Event::warning("catalogue", "the Catalogue was not read");
                log.record(event.with_cause(&error));
                (None, 0)
            }
        };
        let keeper = Self {
            files,
            importers,
            store,
        };
        (keeper, unread)
    }

    /// Everything that the user imported.
    pub(crate) fn catalogue(&self) -> Arc<Catalogue> {
        let catalogue = self.store.as_ref().map(CatalogueStore::catalogue);
        Arc::new(catalogue.unwrap_or_default())
    }

    /// Reads what `file` would bring.
    pub(crate) fn preview(
        &self,
        importer: ComponentId,
        file: &FileLocation,
    ) -> Result<ImportedArticles, FileProblem> {
        let importer = self.importers.find(importer)?;
        let limit = ByteLimit::new(importer.size_limit());
        Ok(importer.read(&self.files.read(file, limit)?)?)
    }

    /// Changes the Catalogue on the disk and returns the new one.
    pub(crate) fn change(
        &mut self,
        change: CatalogueChange,
    ) -> Result<Arc<Catalogue>, FileProblem> {
        let store = self.store.as_mut().ok_or(FileError::NotFound)?;
        match change {
            CatalogueChange::Import(set) => store.add(self.files, set)?,
            CatalogueChange::Remove(id) => store.remove(id)?,
        }
        Ok(self.catalogue())
    }
}

fn event(problem: UnreadSet) -> Event {
    let warning = |message| Event::warning("catalogue", message);
    match problem {
        UnreadSet::Newer => warning("a file was left out, because a newer version wrote it"),
        UnreadSet::Damaged => warning("a file was left out, because it is damaged"),
        UnreadSet::Unreadable(error) => warning("a file was not read").with_cause(&error),
        _ => warning("a file was left out"),
    }
}
