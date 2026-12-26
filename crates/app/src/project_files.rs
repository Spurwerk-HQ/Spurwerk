// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading and writing Project files on a thread of its own.

use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;
use spwk_project::api::Project;

use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;
use crate::model::Message;

/// Something to do with a file.
#[derive(Debug)]
pub(crate) enum FileJob {
    /// Reads a Project.
    Read(FileLocation),
    /// Writes a Project.
    Write {
        /// The file to write.
        file: FileLocation,
        /// A file that is never replaced.
        protected: Option<FileLocation>,
        /// What to write.
        project: Box<Project>,
        /// The number of the state that `project` is.
        state: u64,
    },
}

/// What became of a job.
#[derive(Debug)]
pub(crate) enum FileResult {
    /// A Project was read or not.
    Read(FileLocation, Result<Opened<Project>, FileProblem>),
    /// The state with this number was written or not.
    Written(FileLocation, u64, Result<(), FileProblem>),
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
    /// The file is the one that the job protects.
    #[error("the damaged original would be replaced")]
    Protected,
}

impl Loggable for FileProblem {}

/// Does the waiting jobs in their order until no more can come.
pub(crate) fn work(
    files: &dyn FileService,
    storage: &mut dyn Storage<Scope = Project>,
    log: &Logger,
    waiting: &Receiver<FileJob>,
    done: &Sender<Message>,
) {
    for job in waiting {
        let result = match job {
            FileJob::Read(file) => {
                let opened = read(files, storage, &file);
                note(log, "not opened", opened.as_ref().err());
                FileResult::Read(file, opened)
            }
            FileJob::Write {
                file,
                protected,
                project,
                state,
            } => {
                let written = write(files, storage, &file, protected.as_ref(), &project);
                note(log, "not saved", written.as_ref().err());
                FileResult::Written(file, state, written)
            }
        };
        // The program may be ending.
        let _received = done.send(Message::File(result));
    }
}

fn note(log: &Logger, message: &'static str, problem: Option<&FileProblem>) {
    if let Some(problem) = problem {
        log.record(Event::warning("project", message).with_cause(problem));
    }
}

fn read(
    files: &dyn FileService,
    storage: &mut dyn Storage<Scope = Project>,
    file: &FileLocation,
) -> Result<Opened<Project>, FileProblem> {
    let content = files.read(file, ByteLimit::new(storage.size_limit()))?;
    Ok(storage.read(&content)?)
}

fn write(
    files: &dyn FileService,
    storage: &mut dyn Storage<Scope = Project>,
    file: &FileLocation,
    protected: Option<&FileLocation>,
    project: &Project,
) -> Result<(), FileProblem> {
    if protected.is_some_and(|protected| files.is_same_file(file, protected)) {
        return Err(FileProblem::Protected);
    }
    let content = storage.write(project)?;
    Ok(files.save(file, &mut |out| out.write_all(&content))?)
}
