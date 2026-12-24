// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading and writing Project files and their earlier versions on a thread of its own.

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::Exporter;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;
use spwk_project::api::Project;
use spwk_store_autosave::api::AutosaveError;
use spwk_ui::api::Autosave;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::VersionKey;

use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;
use crate::model::Message;
use crate::version_keeper::VersionKeeper;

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
    /// Writes a Project for other programs.
    Export(ExportJob),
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
    /// Notes something about earlier versions.
    Note(VersionNote),
}

/// A Project to write for other programs.
#[derive(Debug)]
pub(crate) struct ExportJob {
    /// The exporter to use.
    pub(crate) exporter: ComponentId,
    /// The file to write.
    pub(crate) file: FileLocation,
    /// The file of the Project itself, which is never replaced.
    pub(crate) protected: Option<FileLocation>,
    /// The tag of the language in which articles are named.
    pub(crate) language: String,
    /// What to write.
    pub(crate) project: Arc<Project>,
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
    /// The thread begins and knows the earlier versions.
    Started,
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
    /// The versions follow what was noted.
    Noted,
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
    /// This build has no such exporter.
    #[error("there is no exporter {0}")]
    NoExporter(&'static str),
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
            AutosaveError::Unknown | _ => Self::Versions(error),
        }
    }
}

/// What the thread works with.
pub(crate) struct FileWorker<'a> {
    pub(crate) files: &'a dyn FileService,
    pub(crate) storage: Box<dyn Storage<Scope = Project>>,
    pub(crate) exporters: Vec<Box<dyn Exporter>>,
    pub(crate) log: &'a Logger,
    pub(crate) versions: VersionKeeper<'a>,
}

impl FileWorker<'_> {
    /// Does the waiting jobs in their order until no more can come.
    pub(crate) fn work(mut self, waiting: &Receiver<FileJob>, done: &Sender<Message>) {
        let mut result = FileResult::Started;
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
            FileJob::Export(job) => {
                let exported = self.export(&job);
                self.note("not exported", exported.as_ref().err());
                FileResult::Exported(job.file, exported)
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
            FileJob::Note(note) => {
                match note {
                    VersionNote::Autosave(autosave) => self.versions.set(autosave),
                    VersionNote::Left => self.versions.leave(),
                    VersionNote::Undone => self.versions.undone(),
                    VersionNote::GivenUp(version) => self.versions.give_up(version),
                }
                FileResult::Noted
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

    fn export(&self, job: &ExportJob) -> Result<(), FileProblem> {
        self.refuse_protected(&job.file, job.protected.as_ref())?;
        let mut exporters = self.exporters.iter();
        let exporter = exporters.find(|one| one.descriptor().component.id == job.exporter);
        let exporter = exporter.ok_or(FileProblem::NoExporter(job.exporter.as_str()))?;
        let content = exporter.export(ExportSource {
            project: &job.project,
            language: &job.language,
        })?;
        Ok(self
            .files
            .save(&job.file, &mut |out| out.write_all(&content))?)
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
