// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Catalogue on the disk and the imports into it (ADR-0054 rule 10).

use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::CatalogueCommand;
use spwk_catalogue::api::CatalogueEditor;
use spwk_catalogue::api::CatalogueHistory;
use spwk_catalogue::api::PublishedSet;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::ImportedVehicle;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_store_catalogue::api::CatalogueError;
use spwk_store_catalogue::api::CatalogueStore;
use spwk_store_catalogue::api::PublishedError;
use spwk_store_catalogue::api::UnreadSet;
use spwk_store_catalogue::api::read_published_folder;
use spwk_ui::api::UnreadSets;

use crate::file_problem::FileProblem;
use crate::importers::Importers;
use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;

impl Loggable for CatalogueError {}
impl Loggable for FileError {}
impl Loggable for PublishedError {}

/// A change of the Catalogue that the user wants.
#[derive(Clone, Debug)]
pub(crate) enum CatalogueChange {
    Execute(CatalogueCommand),
    Undo,
    Redo,
}

/// A layout of another program.
#[derive(Debug)]
pub(crate) struct ReadLayout {
    /// The Project that it becomes by what its file says.
    pub(crate) import: LayoutImport,
    /// The same with the articles that the importer suggests, if there are any.
    pub(crate) confirmed: Option<LayoutImport>,
    /// The vehicles that its file holds besides.
    pub(crate) vehicles: Vec<ImportedVehicle>,
}

/// The Catalogue after a change.
#[derive(Clone, Debug)]
pub(crate) struct ChangedCatalogue {
    pub(crate) catalogue: Arc<Catalogue>,
    pub(crate) history: CatalogueHistory,
}

/// Reads and changes the Catalogue of the user.
pub(crate) struct CatalogueKeeper<'a> {
    files: &'a dyn FileService,
    importers: Importers,
    /// `None` if the data root has no folder for the Catalogue.
    store: Option<CatalogueStore>,
    editor: CatalogueEditor,
    /// The data sets that come with the program.
    shipped: Vec<Arc<PublishedSet>>,
}

impl<'a> CatalogueKeeper<'a> {
    /// Reads the user's part of the Catalogue in the first folder and the data sets that come with
    /// the program in the second; also returns the number of files that cannot be used.
    pub(crate) fn open(
        files: &'a dyn FileService,
        log: &Logger,
        importers: Importers,
        (folder, shipped): (Option<FileLocation>, Option<FileLocation>),
    ) -> (Self, UnreadSets) {
        let opened = folder.map(|folder| CatalogueStore::open(files, folder));
        let (store, imported) = match opened {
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
        let (sets, unread) =
            shipped.map_or_else(Default::default, |folder| read_shipped(files, log, &folder));
        let imports = store.as_ref().map(CatalogueStore::imports);
        let keeper = Self {
            files,
            importers,
            store,
            editor: CatalogueEditor::new(imports.unwrap_or_default()),
            shipped: sets,
        };
        let unread = UnreadSets {
            imported,
            shipped: unread,
        };
        (keeper, unread)
    }

    /// Everything that the user imported and that comes with the program.
    pub(crate) fn catalogue(&self) -> Arc<Catalogue> {
        let catalogue = Catalogue::of(self.editor.imports().to_vec());
        Arc::new(catalogue.with_published(self.shipped.clone()))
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

    /// Reads the layout in `file` and finds its pieces in the Catalogue.
    pub(crate) fn read_layout(&self, file: &FileLocation) -> Result<ReadLayout, FileProblem> {
        let importer = self.importers.for_layout(file)?;
        let limit = ByteLimit::new(importer.size_limit());
        let layout = importer.read(&self.files.read(file, limit)?)?;
        let catalogue = self.catalogue();
        let read = |suggestions| LayoutImport::new(&layout, &catalogue, suggestions);
        let import = read(Suggestions::Unconfirmed)?;
        let has_suggestions = import.suggested() > 0;
        let confirmed = has_suggestions.then(|| read(Suggestions::Confirmed));
        Ok(ReadLayout {
            import,
            confirmed: confirmed.transpose()?,
            vehicles: layout.vehicles,
        })
    }

    /// Changes the Catalogue on the disk and returns the new one.
    pub(crate) fn change(
        &mut self,
        change: CatalogueChange,
    ) -> Result<ChangedCatalogue, FileProblem> {
        let store = self.store.as_mut().ok_or(FileError::NotFound)?;
        let mut editor = self.editor.clone();
        match change {
            CatalogueChange::Execute(command) => editor.execute(command),
            CatalogueChange::Undo => editor.undo(),
            CatalogueChange::Redo => editor.redo(),
        }
        store.keep(self.files, editor.imports())?;
        self.editor = editor;
        Ok(ChangedCatalogue {
            catalogue: self.catalogue(),
            history: self.editor.history(),
        })
    }
}

/// The data sets in `folder` and the number of files there that cannot be used.
fn read_shipped(
    files: &dyn FileService,
    log: &Logger,
    folder: &FileLocation,
) -> (Vec<Arc<PublishedSet>>, usize) {
    match read_published_folder(files, folder) {
        Ok((sets, unread)) => {
            for problem in &unread {
                let event = Event::warning("catalogue", "a data set of the program was left out");
                log.record(event.with_cause(problem));
            }
            (sets.into_iter().map(Arc::new).collect(), unread.len())
        }
        Err(FileError::NotFound) => Default::default(),
        Err(error) => {
            let event = Event::warning("catalogue", "the data sets of the program were not read");
            log.record(event.with_cause(&error));
            Default::default()
        }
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
