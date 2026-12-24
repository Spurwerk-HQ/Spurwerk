// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The open Project with its file, as the model thread owns it (04 §5.1).

use std::sync::Arc;

use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::PartReport;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::WriteError;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_ui::api::Changes;
use spwk_ui::api::MissingPart;
use spwk_ui::api::MissingReason;
use spwk_ui::api::OpenFailure;
use spwk_ui::api::ProjectAccess;
use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectPart;
use spwk_ui::api::ProjectRequest;
use spwk_ui::api::ProjectState;
use spwk_ui::api::SaveProblem;
use spwk_ui::api::Work;

use crate::project_files::FileJob;
use crate::project_files::FileProblem;
use crate::project_files::FileResult;

/// What the model thread is told.
#[derive(Debug)]
pub(crate) enum Message {
    /// The window asks for something.
    Request(ProjectRequest),
    /// A file is read or written.
    File(FileResult),
    /// The window is gone.
    End,
}

/// What follows from a message.
#[derive(Debug, Default)]
pub(crate) struct Reaction {
    /// What the file thread has to do.
    pub(crate) job: Option<FileJob>,
    /// What the user has to know.
    pub(crate) message: Option<ProjectMessage>,
}

/// The open Project with its file.
#[derive(Debug)]
pub(crate) struct Model {
    editor: Editor,
    /// Counts the Projects that took the place of another.
    opening: u64,
    file: Option<FileLocation>,
    access: ProjectAccess,
    /// How many jobs the file thread still has.
    jobs: usize,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            editor: Editor::unsaved(Project::default()),
            opening: 0,
            file: None,
            access: ProjectAccess::Editable,
            jobs: 0,
        }
    }
}

impl Model {
    /// The state as the window shows it.
    pub(crate) fn state(&self) -> ProjectState {
        ProjectState {
            project: Arc::new(self.editor.project().clone()),
            opening: self.opening,
            file: self.file.clone(),
            access: self.access.clone(),
            changes: if self.editor.is_changed() {
                Changes::Unsaved
            } else {
                Changes::None
            },
            undo: self.editor.next_undo(),
            redo: self.editor.next_redo(),
            work: if self.jobs == 0 {
                Work::Done
            } else {
                Work::Busy
            },
        }
    }

    /// Does what the window asks for.
    pub(crate) fn request(&mut self, request: ProjectRequest) -> Reaction {
        let is_editable = self.access == ProjectAccess::Editable;
        let job = match request {
            ProjectRequest::New => {
                *self = Self {
                    jobs: self.jobs,
                    opening: self.opening + 1,
                    ..Self::default()
                };
                None
            }
            ProjectRequest::Open(file) => Some(FileJob::Read(file)),
            ProjectRequest::Save if is_editable => {
                self.file.clone().map(|file| self.write(file, None))
            }
            ProjectRequest::SaveAs(file) if self.access.allows_copy() => {
                let original = self.file.clone().filter(|_| !is_editable);
                Some(self.write(file, original))
            }
            ProjectRequest::Edit(command) if is_editable => {
                // The plan stays as it is when it refuses the command.
                let _refused = self.editor.execute(command);
                None
            }
            ProjectRequest::Undo => {
                self.editor.undo();
                None
            }
            ProjectRequest::Redo => {
                self.editor.redo();
                None
            }
            ProjectRequest::Save | ProjectRequest::SaveAs(_) | ProjectRequest::Edit(_) | _ => None,
        };
        self.jobs += usize::from(job.is_some());
        Reaction { job, message: None }
    }

    fn write(&self, file: FileLocation, protected: Option<FileLocation>) -> FileJob {
        FileJob::Write {
            file,
            protected,
            project: Box::new(self.editor.project().clone()),
            state: self.editor.state(),
        }
    }

    /// Takes over what the file thread did; returns what the user has to know.
    pub(crate) fn file_done(&mut self, result: FileResult) -> Reaction {
        self.jobs = self.jobs.saturating_sub(1);
        let message = match result {
            FileResult::Read(file, Ok(opened)) => self.open(file, opened),
            FileResult::Read(file, Err(problem)) => Some(ProjectMessage::NotOpened(
                file.name(),
                open_failure(problem),
            )),
            FileResult::Written(file, state, Ok(())) => {
                self.file = Some(file);
                self.access = ProjectAccess::Editable;
                self.editor.mark_saved(state);
                None
            }
            FileResult::Written(file, _, Err(problem)) => Some(ProjectMessage::NotSaved(
                file.name(),
                save_problem(&problem),
            )),
        };
        Reaction { job: None, message }
    }

    fn open(&mut self, file: FileLocation, opened: Opened<Project>) -> Option<ProjectMessage> {
        self.editor = Editor::opened(opened.scope);
        self.opening += 1;
        self.file = Some(file);
        self.access = match opened.access {
            Access::Editable => ProjectAccess::Editable,
            Access::ReadOnly(parts) => {
                ProjectAccess::ReadOnly(parts.into_iter().filter_map(missing_part).collect())
            }
        };
        (self.access != ProjectAccess::Editable).then_some(ProjectMessage::OpenedReadOnly)
    }
}

fn missing_part(report: PartReport) -> Option<MissingPart> {
    let part = match report.part {
        spwk_format_project::api::PROJECT => ProjectPart::Settings,
        spwk_format_project::api::ARTICLES => ProjectPart::Articles,
        spwk_format_project::api::TRACK => ProjectPart::Track,
        _ => return None,
    };
    let reason = match report.problem {
        PartProblem::Damaged => MissingReason::Damaged,
        PartProblem::Newer => MissingReason::Newer,
    };
    Some(MissingPart { part, reason })
}

fn open_failure(problem: FileProblem) -> OpenFailure {
    match problem {
        FileProblem::File(FileError::NotFound) => OpenFailure::Missing,
        FileProblem::File(FileError::Denied) => OpenFailure::Denied,
        FileProblem::File(FileError::TooLarge) | FileProblem::Read(ReadError::TooLarge) => {
            OpenFailure::TooLarge
        }
        FileProblem::Read(ReadError::NotThisKind) => OpenFailure::NoProject,
        FileProblem::Read(ReadError::Refused(_)) => OpenFailure::Broken,
        FileProblem::Read(ReadError::OtherPreRelease(version)) => {
            OpenFailure::OtherPreRelease(version)
        }
        FileProblem::Read(ReadError::Newer) => OpenFailure::Newer,
        FileProblem::File(_)
        | FileProblem::Read(_)
        | FileProblem::Write(_)
        | FileProblem::Protected => OpenFailure::Unreadable,
    }
}

fn save_problem(problem: &FileProblem) -> SaveProblem {
    match problem {
        FileProblem::File(FileError::NotFound) => SaveProblem::NoFolder,
        FileProblem::File(FileError::Denied) => SaveProblem::Denied,
        FileProblem::File(FileError::NoSpace) => SaveProblem::NoSpace,
        FileProblem::Write(WriteError::TooLarge) => SaveProblem::TooLarge,
        FileProblem::Protected => SaveProblem::DamagedOriginal,
        FileProblem::File(_) | FileProblem::Read(_) | FileProblem::Write(_) => {
            SaveProblem::NotWritten
        }
    }
}
