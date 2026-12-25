// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading and writing Project files and their earlier versions on a thread of its own.

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Catalogue;
use spwk_image_decoder::api::Thumbnail;
use spwk_l10n::api::Languages;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::Storage;
use spwk_prices::api::PriceList;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui::api::Autosave;
use spwk_ui::api::ExportJob;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::ListRequest;
use spwk_ui::api::UnreadPrices;
use spwk_ui::api::UnreadSets;
use spwk_ui::api::VersionKey;

use crate::catalogue_keeper::CatalogueChange;
use crate::catalogue_keeper::CatalogueKeeper;
use crate::catalogue_keeper::ChangedCatalogue;
use crate::catalogue_keeper::ReadLayout;
use crate::collection_keeper::CollectionJob;
use crate::collection_keeper::CollectionKeeper;
use crate::collection_keeper::CollectionResult;
use crate::collection_keeper::FoundCollection;
use crate::exporters::Exporters;
use crate::file_problem::FileProblem;
use crate::list_importers::ListImporters;
use crate::log::event::Event;
use crate::log::logger::Logger;
use crate::model::Message;
use crate::price_keeper::ChangedPrices;
use crate::price_keeper::PriceChange;
use crate::price_keeper::PriceKeeper;
use crate::vehicle_importers::VehicleImporters;
use crate::version_keeper::KeptVersions;
use crate::version_keeper::VersionKeeper;

/// The most columns and rows of an image on the screen.
const IMAGE_SIDE: usize = 1_024;

/// A note of the Project that was opened as this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NotePlace {
    pub(crate) opening: u64,
    pub(crate) note: ObjectId,
}

/// Something to do with a file.
#[derive(Debug)]
pub(crate) enum FileJob {
    /// Reads a Project, unless it is open already.
    Read {
        /// The number that the Project gets.
        opening: u64,
        /// Its file.
        file: FileLocation,
        /// The open Projects that have a file.
        open: Vec<(u64, FileLocation)>,
    },
    /// Reads an earlier version of a Project, which gets this number.
    ReadVersion(u64, KeptVersion),
    /// Writes a Project.
    Write {
        /// The number of the Project.
        opening: u64,
        /// The file to write.
        file: FileLocation,
        /// The name of the Project in that file.
        name: String,
        /// A file that is never replaced.
        protected: Option<FileLocation>,
        /// The files of the other open Projects, which are never replaced either.
        others: Vec<FileLocation>,
        /// What to write.
        project: Box<Project>,
        /// The number of the state that `project` is.
        state: u64,
    },
    /// Writes a file for other programs and people.
    Export {
        /// The file to write.
        file: FileLocation,
        /// The files of the open Projects, which are never replaced.
        protected: Vec<FileLocation>,
        /// What to write.
        job: ExportJob,
        /// The open Project.
        project: Arc<Project>,
    },
    /// Keeps a version of an open Project, which has unsaved changes.
    Keep {
        /// The number of the Project.
        opening: u64,
        /// Its file, if it has one.
        file: Option<FileLocation>,
        /// Its name, if it has one.
        name: Option<String>,
        /// What to keep.
        project: Box<Project>,
        /// The number of the state that `project` is.
        state: u64,
    },
    /// Reads a file that is to belong to this note.
    Attach(NotePlace, FileLocation),
    /// Makes an image ready for the screen.
    ReadImage(Box<Attachment>),
    /// Notes something about earlier versions.
    Note(VersionNote),
    /// Reads what a file of another program would bring into the Catalogue.
    Preview(ComponentId, FileLocation),
    /// Reads a layout of another program.
    ReadLayout(FileLocation),
    /// Reads the vehicles in a file of another program.
    ReadVehicles(FileLocation),
    /// Changes the Catalogue.
    Change(CatalogueChange),
    /// Sets documents in one of these languages from now on.
    Languages(Languages),
    /// Reads a list of articles.
    ReadList(ListRequest),
    /// Changes the prices of the user.
    ChangePrices(PriceChange),
    /// Works with the Collection.
    Collection(CollectionJob),
}

/// What the earlier versions have to follow.
#[derive(Clone, Copy, Debug)]
pub(crate) enum VersionNote {
    /// The user keeps versions in another way.
    Autosave(Autosave),
    /// The Project with this number is put away, with its changes saved or not wanted.
    Left(u64),
    /// Every open Project is put away like that, and the Collection too.
    AllLeft,
    /// The Project with this number is again as its file holds it.
    Undone(u64),
    /// The unsaved changes of a version are not wanted.
    GivenUp(VersionKey),
}

/// What the thread finds in the data root when it begins.
#[derive(Debug)]
pub(crate) struct Start {
    pub(crate) catalogue: Arc<Catalogue>,
    /// How many files of the Catalogue cannot be used.
    pub(crate) unread: UnreadSets,
    /// The prices, or that their file cannot be used.
    pub(crate) prices: Result<Arc<PriceList>, UnreadPrices>,
    pub(crate) collection: FoundCollection,
}

/// What became of a job.
#[derive(Debug)]
pub(crate) enum FileResult {
    /// The thread begins and knows the earlier versions and the files of the user.
    Started(Start),
    /// The Project with this number was read or not.
    Read(u64, FileLocation, Result<Opened<Project>, FileProblem>),
    /// The file is that of the open Project with this number.
    IsOpen(u64),
    /// An earlier version, which gets this number, was read or not.
    ReadVersion(u64, KeptVersion, Result<Opened<Project>, FileProblem>),
    /// A state of the Project with the first number was written or not.
    Written(u64, FileLocation, u64, Result<(), FileProblem>),
    /// The file was written for other programs or not.
    Exported(FileLocation, Result<(), FileProblem>),
    /// A state of the Project with the first number was kept or not.
    Kept(u64, u64, Result<(), FileProblem>),
    /// A file for this note was read or not.
    Attached(NotePlace, FileLocation, Result<Attachment, FileProblem>),
    /// The image with this content is ready for the screen or cannot be read.
    Image(ContentHash, Option<Thumbnail>),
    /// The versions follow what was noted.
    Noted,
    /// This is what an import would bring.
    Previewed(FileLocation, Result<ImportedArticles, FileProblem>),
    /// This is the layout in the file.
    LayoutRead(FileLocation, Result<Box<ReadLayout>, FileProblem>),
    /// These are the vehicles in the file.
    VehiclesRead(FileLocation, Result<ImportedVehicles, FileProblem>),
    /// The Catalogue after a change, if it was made.
    Changed(CatalogueChange, Result<ChangedCatalogue, FileProblem>),
    /// This is the list in the file.
    ListRead(ListRequest, Result<ImportedList, FileProblem>),
    /// The prices after a change, if it was made.
    PricesChanged(Result<ChangedPrices, FileProblem>),
    /// What became of a job with the Collection.
    Collection(CollectionResult),
}

/// What the thread works with.
pub(crate) struct FileWorker<'a> {
    pub(crate) files: &'a dyn FileService,
    pub(crate) storage: Box<dyn Storage<Scope = Project>>,
    pub(crate) exporters: Exporters,
    pub(crate) log: &'a Logger,
    pub(crate) versions: VersionKeeper<'a>,
    pub(crate) catalogue: CatalogueKeeper<'a>,
    pub(crate) lists: ListImporters,
    pub(crate) vehicles: VehicleImporters,
    pub(crate) prices: PriceKeeper<'a>,
    pub(crate) collection: CollectionKeeper<'a>,
}

impl FileWorker<'_> {
    /// Tells what is there at the `start`, and does the waiting jobs in their order until no more
    /// can come.
    pub(crate) fn work(
        mut self,
        start: Start,
        waiting: &Receiver<FileJob>,
        done: &Sender<Message>,
    ) {
        let mut result = FileResult::Started(start);
        loop {
            // The program may be ending.
            let versions = KeptVersions {
                projects: self.versions.versions(),
                collection: self.collection.versions(),
            };
            let _received = done.send(Message::File(Box::new(result), versions));
            let Ok(job) = waiting.recv() else {
                return;
            };
            result = self.run(job);
        }
    }

    fn run(&mut self, job: FileJob) -> FileResult {
        match job {
            FileJob::Read {
                opening,
                file,
                open,
            } => self.open(opening, file, &open),
            FileJob::ReadVersion(opening, version) => {
                let opened = self.read_version(version.key);
                self.note("earlier version not opened", opened.as_ref().err());
                if opened.is_ok() {
                    self.versions.opened_version(opening, version.key);
                }
                FileResult::ReadVersion(opening, version, opened)
            }
            FileJob::Write {
                opening,
                file,
                name,
                protected,
                others,
                project,
                state,
            } => {
                let written = if self.is_among(&file, &others) {
                    Err(FileProblem::OtherProject)
                } else {
                    self.write((opening, &file), &name, protected.as_slice(), &project)
                };
                self.note("not saved", written.as_ref().err());
                FileResult::Written(opening, file, state, written)
            }
            FileJob::Export {
                file,
                protected,
                job,
                project,
            } => {
                let exported = self.export(&file, &protected, &job, &project);
                self.note("not exported", exported.as_ref().err());
                FileResult::Exported(file, exported)
            }
            FileJob::Keep {
                opening,
                file,
                name,
                project,
                state,
            } => {
                let kept = self.keep(opening, file.as_ref(), name.as_deref(), &project);
                self.note("no version kept", kept.as_ref().err());
                FileResult::Kept(opening, state, kept)
            }
            FileJob::Attach(note, file) => {
                let read = self.read_attachment(&file);
                self.note("not attached", read.as_ref().err());
                FileResult::Attached(note, file, read)
            }
            FileJob::ReadImage(image) => {
                let thumbnail = spwk_image_decoder::api::thumbnail(&image, IMAGE_SIDE);
                FileResult::Image(image.hash(), thumbnail.ok())
            }
            FileJob::Languages(languages) => {
                self.exporters = Exporters::built_in(&languages);
                FileResult::Noted
            }
            FileJob::Note(note) => {
                self.note_version(note);
                FileResult::Noted
            }
            FileJob::Preview(importer, file) => {
                let read = self.catalogue.preview(importer, &file);
                self.note("not imported", read.as_ref().err());
                FileResult::Previewed(file, read)
            }
            FileJob::ReadLayout(file) => {
                let read = self.catalogue.read_layout(&file);
                self.note("layout not imported", read.as_ref().err());
                FileResult::LayoutRead(file, read.map(Box::new))
            }
            FileJob::ReadVehicles(file) => self.read_vehicles(file),
            FileJob::Change(change) => self.change_catalogue(change),
            FileJob::ReadList(request) => {
                let read = self.lists.read(self.files, &request);
                self.note("list not imported", read.as_ref().err());
                FileResult::ListRead(request, read)
            }
            FileJob::ChangePrices(change) => {
                let changed = self.prices.change(change);
                self.note("prices not changed", changed.as_ref().err());
                FileResult::PricesChanged(changed)
            }
            FileJob::Collection(job) => FileResult::Collection(self.collection.run(job)),
        }
    }

    fn read_vehicles(&mut self, file: FileLocation) -> FileResult {
        let read = self.vehicles.read(self.files, &file);
        self.note("vehicles not imported", read.as_ref().err());
        FileResult::VehiclesRead(file, read)
    }

    fn change_catalogue(&mut self, change: CatalogueChange) -> FileResult {
        let changed = self.catalogue.change(change.clone());
        self.note("Catalogue not changed", changed.as_ref().err());
        FileResult::Changed(change, changed)
    }

    fn note_version(&mut self, note: VersionNote) {
        match note {
            VersionNote::Autosave(autosave) => {
                self.versions.set(autosave);
                self.collection.set(autosave);
            }
            VersionNote::Left(opening) => self.versions.leave(opening),
            VersionNote::AllLeft => {
                self.versions.leave_all();
                self.collection.leave();
            }
            VersionNote::Undone(opening) => self.versions.undone(opening),
            VersionNote::GivenUp(version) => self.versions.give_up(version),
        }
    }

    /// Reads the Project in `file`, unless it is one of those that are `open`.
    fn open(
        &mut self,
        opening: u64,
        file: FileLocation,
        open: &[(u64, FileLocation)],
    ) -> FileResult {
        let mut open = open.iter();
        let known = open.find(|(_, other)| self.files.is_same_file(&file, other));
        if let Some((known, _)) = known {
            return FileResult::IsOpen(*known);
        }
        let opened = self.read(&file);
        self.note("not opened", opened.as_ref().err());
        if opened.is_ok() {
            self.versions.opened(opening, &file);
        }
        FileResult::Read(opening, file, opened)
    }

    fn note(&self, message: &'static str, problem: Option<&FileProblem>) {
        if let Some(problem) = problem {
            let event = Event::warning("project", message);
            self.log.record(event.with_cause(problem));
        }
    }

    fn limit(&self) -> ByteLimit {
        ByteLimit::new(self.storage.size_limit())
    }

    fn read(&mut self, file: &FileLocation) -> Result<Opened<Project>, FileProblem> {
        let content = self.files.read(file, self.limit())?;
        Ok(self.storage.read(&content)?)
    }

    fn read_version(&mut self, version: VersionKey) -> Result<Opened<Project>, FileProblem> {
        let content = self.versions.read(version, self.limit())?;
        Ok(self.storage.read(&content)?)
    }

    fn read_attachment(&self, file: &FileLocation) -> Result<Attachment, FileProblem> {
        let limit = u64::try_from(Attachment::MAX_BYTES).unwrap_or(u64::MAX);
        let content = self.files.read(file, ByteLimit::new(limit))?;
        let extension = file.as_path().extension().unwrap_or_default();
        Ok(Attachment::new(&content, &extension.to_string_lossy())?)
    }

    fn write(
        &mut self,
        (opening, file): (u64, &FileLocation),
        name: &str,
        protected: &[FileLocation],
        project: &Project,
    ) -> Result<(), FileProblem> {
        self.refuse_protected(file, protected)?;
        let content = self.storage.write(project)?;
        // A file that cannot be read is no reason not to save.
        let replaced = self.files.read(file, self.limit()).ok();
        let replaced = replaced.filter(|replaced| *replaced != content);
        self.files.save(file, &mut |out| out.write_all(&content))?;
        self.versions
            .saved((opening, file), name, replaced.as_deref());
        Ok(())
    }

    fn export(
        &self,
        file: &FileLocation,
        protected: &[FileLocation],
        job: &ExportJob,
        project: &Project,
    ) -> Result<(), FileProblem> {
        self.refuse_protected(file, protected)?;
        let content = self.exporters.export(
            job,
            project,
            (&self.catalogue.catalogue(), self.prices.prices()),
        )?;
        Ok(self.files.save(file, &mut |out| out.write_all(&content))?)
    }

    fn refuse_protected(
        &self,
        file: &FileLocation,
        protected: &[FileLocation],
    ) -> Result<(), FileProblem> {
        if self.is_among(file, protected) {
            return Err(FileProblem::Protected);
        }
        Ok(())
    }

    fn is_among(&self, file: &FileLocation, others: &[FileLocation]) -> bool {
        let mut others = others.iter();
        others.any(|other| self.files.is_same_file(file, other))
    }

    fn keep(
        &mut self,
        opening: u64,
        file: Option<&FileLocation>,
        name: Option<&str>,
        project: &Project,
    ) -> Result<(), FileProblem> {
        let content = self.storage.write(project)?;
        Ok(self.versions.keep(opening, file, name, &content)?)
    }
}
