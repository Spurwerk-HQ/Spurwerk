// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading and writing Project files and their earlier versions on a thread of its own.

use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_attachment::api::Attachment;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::Storage;
use spwk_project::api::Project;
use spwk_ui::api::ExportJob;
use spwk_ui::api::VersionKey;

use crate::catalogue_keeper::CatalogueChange;
use crate::catalogue_keeper::CatalogueKeeper;
use crate::collection_keeper::CollectionKeeper;
use crate::exporters::Exporters;
use crate::file_job::FileJob;
use crate::file_job::FileResult;
use crate::file_job::Start;
use crate::file_job::VersionNote;
use crate::file_jobs::FileJobs;
use crate::file_problem::FileProblem;
use crate::list_importers::ListImporters;
use crate::log::event::Event;
use crate::log::logger::Logger;
use crate::model::Message;
use crate::price_keeper::PriceKeeper;
use crate::vehicle_importers::VehicleImporters;
use crate::version_keeper::KeptVersions;
use crate::version_keeper::VersionKeeper;

/// The most columns and rows of an image on the screen.
const IMAGE_SIDE: usize = 1_024;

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
    /// Tells what is there at the `start`, and does the waiting jobs in the order of [`FileJobs`]
    /// until no more can come.
    pub(crate) fn work(
        mut self,
        start: Start,
        waiting: &Receiver<FileJob>,
        done: &Sender<Message>,
    ) {
        let mut jobs = FileJobs::new(waiting);
        let mut result = FileResult::Started(start);
        loop {
            // The program may be ending.
            let versions = KeptVersions {
                projects: self.versions.versions(),
                collection: self.collection.versions(),
            };
            let _received = done.send(Message::File(Box::new(result), versions));
            let Some(job) = jobs.next() else {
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
            FileJob::Preview(file) => {
                let read = self.catalogue.preview(&file);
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
