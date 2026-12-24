// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading and writing Project files and their earlier versions on a thread of its own.

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_attachment::api::Attachment;
use spwk_attachment::api::AttachmentError;
use spwk_catalogue::api::Catalogue;
use spwk_image_decoder::api::Thumbnail;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::ObjectId;
use spwk_store_autosave::api::AutosaveError;
use spwk_store_catalogue::api::CatalogueError;
use spwk_ui::api::Autosave;
use spwk_ui::api::ExportJob;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::UnreadSets;
use spwk_ui::api::VersionKey;

use crate::catalogue_keeper::CatalogueChange;
use crate::catalogue_keeper::CatalogueKeeper;
use crate::exporters::Exporters;
use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;
use crate::model::Message;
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
    /// Reads a Project.
    Read(FileLocation),
    /// Reads an earlier version of a Project.
    ReadVersion(KeptVersion),
    /// Writes a Project.
    Write {
        /// The file to write.
        file: FileLocation,
        /// The name of the Project in that file.
        name: String,
        /// A file that is never replaced.
        protected: Option<FileLocation>,
        /// What to write.
        project: Box<Project>,
        /// The number of the state that `project` is.
        state: u64,
    },
    /// Writes a file for other programs and people.
    Export {
        /// The file to write.
        file: FileLocation,
        /// The file of the Project itself, which is never replaced.
        protected: Option<FileLocation>,
        /// What to write.
        job: ExportJob,
        /// The open Project.
        project: Arc<Project>,
    },
    /// Keeps a version of the open Project, which has unsaved changes.
    Keep {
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
    /// Changes the Catalogue.
    Change(CatalogueChange),
}

/// What the earlier versions have to follow.
#[derive(Clone, Copy, Debug)]
pub(crate) enum VersionNote {
    /// The user keeps versions in another way.
    Autosave(Autosave),
    /// The open Project is put away, with its changes saved or not wanted.
    Left,
    /// The open Project is again as its file holds it.
    Undone,
    /// The unsaved changes of a version are not wanted.
    GivenUp(VersionKey),
}

/// What became of a job.
#[derive(Debug)]
pub(crate) enum FileResult {
    /// The thread begins and knows the earlier versions and the Catalogue, of which this number of
    /// files cannot be used.
    Started(Arc<Catalogue>, UnreadSets),
    /// A Project was read or not.
    Read(FileLocation, Result<Opened<Project>, FileProblem>),
    /// An earlier version was read or not.
    ReadVersion(KeptVersion, Result<Opened<Project>, FileProblem>),
    /// The state with this number was written or not.
    Written(FileLocation, u64, Result<(), FileProblem>),
    /// The file was written for other programs or not.
    Exported(FileLocation, Result<(), FileProblem>),
    /// The state with this number was kept or not.
    Kept(u64, Result<(), FileProblem>),
    /// A file for this note was read or not.
    Attached(NotePlace, FileLocation, Result<Attachment, FileProblem>),
    /// The image with this content is ready for the screen or cannot be read.
    Image(ContentHash, Option<Thumbnail>),
    /// The versions follow what was noted.
    Noted,
    /// This is what an import would bring.
    Previewed(FileLocation, Result<ImportedArticles, FileProblem>),
    /// The Catalogue after a change, if it was made.
    Changed(CatalogueChange, Result<Arc<Catalogue>, FileProblem>),
}

/// Why a job was not done.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum FileProblem {
    /// The file service cannot reach the file.
    #[error(transparent)]
    File(#[from] FileError),
    /// The content is not opened.
    #[error(transparent)]
    Read(#[from] ReadError),
    /// The Project has no file.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The format cannot hold the Project.
    #[error(transparent)]
    Export(#[from] ExportError),
    /// The file is not imported.
    #[error(transparent)]
    Import(#[from] ImportError),
    /// The file cannot belong to a note.
    #[error(transparent)]
    Attachment(#[from] AttachmentError),
    /// This build has no such exporter or importer.
    #[error("there is no component {0}")]
    NoComponent(&'static str),
    /// The Catalogue cannot hold an import.
    #[error(transparent)]
    Catalogue(CatalogueError),
    /// The earlier versions cannot be reached.
    #[error(transparent)]
    Versions(AutosaveError),
    /// The file is the one that the job protects.
    #[error("a protected file would be replaced")]
    Protected,
}

impl Loggable for FileProblem {}

impl From<AutosaveError> for FileProblem {
    fn from(error: AutosaveError) -> Self {
        match error {
            AutosaveError::File(error) => Self::File(error),
            AutosaveError::Write(_) | AutosaveError::Unknown | _ => Self::Versions(error),
        }
    }
}

impl From<CatalogueError> for FileProblem {
    fn from(error: CatalogueError) -> Self {
        match error {
            CatalogueError::File(error) => Self::File(error),
            CatalogueError::TooLarge | _ => Self::Catalogue(error),
        }
    }
}

/// What the thread works with.
pub(crate) struct FileWorker<'a> {
    pub(crate) files: &'a dyn FileService,
    pub(crate) storage: Box<dyn Storage<Scope = Project>>,
    pub(crate) exporters: Exporters,
    pub(crate) log: &'a Logger,
    pub(crate) versions: VersionKeeper<'a>,
    pub(crate) catalogue: CatalogueKeeper<'a>,
}

impl FileWorker<'_> {
    /// Tells that `unread` files of the Catalogue cannot be used, and does the waiting jobs in their
    /// order until no more can come.
    pub(crate) fn work(
        mut self,
        unread: UnreadSets,
        waiting: &Receiver<FileJob>,
        done: &Sender<Message>,
    ) {
        let mut result = FileResult::Started(self.catalogue.catalogue(), unread);
        loop {
            // The program may be ending.
            let _received = done.send(Message::File(result, self.versions.versions()));
            let Ok(job) = waiting.recv() else {
                return;
            };
            result = self.run(job);
        }
    }

    fn run(&mut self, job: FileJob) -> FileResult {
        match job {
            FileJob::Read(file) => {
                let opened = self.read(&file);
                self.note("not opened", opened.as_ref().err());
                if opened.is_ok() {
                    self.versions.opened(&file);
                }
                FileResult::Read(file, opened)
            }
            FileJob::ReadVersion(version) => {
                let opened = self.read_version(version.key);
                self.note("earlier version not opened", opened.as_ref().err());
                if opened.is_ok() {
                    self.versions.opened_version(version.key);
                }
                FileResult::ReadVersion(version, opened)
            }
            FileJob::Write {
                file,
                name,
                protected,
                project,
                state,
            } => {
                let written = self.write(&file, &name, protected.as_ref(), &project);
                self.note("not saved", written.as_ref().err());
                FileResult::Written(file, state, written)
            }
            FileJob::Export {
                file,
                protected,
                job,
                project,
            } => {
                let exported = self.export(&file, protected.as_ref(), &job, &project);
                self.note("not exported", exported.as_ref().err());
                FileResult::Exported(file, exported)
            }
            FileJob::Keep {
                file,
                name,
                project,
                state,
            } => {
                let kept = self.keep(file.as_ref(), name.as_deref(), &project);
                self.note("no version kept", kept.as_ref().err());
                FileResult::Kept(state, kept)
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
            FileJob::Note(note) => {
                match note {
                    VersionNote::Autosave(autosave) => self.versions.set(autosave),
                    VersionNote::Left => self.versions.leave(),
                    VersionNote::Undone => self.versions.undone(),
                    VersionNote::GivenUp(version) => self.versions.give_up(version),
                }
                FileResult::Noted
            }
            FileJob::Preview(importer, file) => {
                let read = self.catalogue.preview(importer, &file);
                self.note("not imported", read.as_ref().err());
                FileResult::Previewed(file, read)
            }
            FileJob::Change(change) => {
                let changed = self.catalogue.change(change.clone());
                self.note("Catalogue not changed", changed.as_ref().err());
                FileResult::Changed(change, changed)
            }
        }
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
        file: &FileLocation,
        name: &str,
        protected: Option<&FileLocation>,
        project: &Project,
    ) -> Result<(), FileProblem> {
        self.refuse_protected(file, protected)?;
        let content = self.storage.write(project)?;
        // A file that cannot be read is no reason not to save.
        let replaced = self.files.read(file, self.limit()).ok();
        let replaced = replaced.filter(|replaced| *replaced != content);
        self.files.save(file, &mut |out| out.write_all(&content))?;
        self.versions.saved(file, name, replaced.as_deref());
        Ok(())
    }

    fn export(
        &self,
        file: &FileLocation,
        protected: Option<&FileLocation>,
        job: &ExportJob,
        project: &Project,
    ) -> Result<(), FileProblem> {
        self.refuse_protected(file, protected)?;
        let content = self.exporters.export(job, project)?;
        Ok(self.files.save(file, &mut |out| out.write_all(&content))?)
    }

    fn refuse_protected(
        &self,
        file: &FileLocation,
        protected: Option<&FileLocation>,
    ) -> Result<(), FileProblem> {
        if protected.is_some_and(|protected| self.files.is_same_file(file, protected)) {
            return Err(FileProblem::Protected);
        }
        Ok(())
    }

    fn keep(
        &mut self,
        file: Option<&FileLocation>,
        name: Option<&str>,
        project: &Project,
    ) -> Result<(), FileProblem> {
        let content = self.storage.write(project)?;
        Ok(self.versions.keep(file, name, &content)?)
    }
}
