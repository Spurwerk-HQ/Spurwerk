// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The open Project with its file, as the model thread owns it (04 §5.1).

use std::mem;
use std::sync::Arc;
use std::time::Duration;

use spwk_plan_check::api::Finding;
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
use spwk_ui::api::Autosave;
use spwk_ui::api::AutosaveSwitch;
use spwk_ui::api::Changes;
use spwk_ui::api::KeptVersion;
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

use crate::project_files::ExportJob;
use crate::project_files::FileJob;
use crate::project_files::FileProblem;
use crate::project_files::FileResult;
use crate::project_files::VersionNote;

/// What the model thread is told.
#[derive(Debug)]
pub(crate) enum Message {
    /// The window asks for something.
    Request(ProjectRequest),
    /// A file is read or written, after which there are these earlier versions.
    File(FileResult, Arc<[KeptVersion]>),
    /// This is what the checks find in a Project.
    Checked(Arc<Project>, Arc<[Finding]>),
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
    /// What a Project without a file is called, if it had a name before.
    name: Option<String>,
    /// How many jobs the file thread still has that the user waits for.
    jobs: usize,
    autosave: Autosave,
    /// The newest state that is kept as an earlier version, or was tried to be.
    kept: Option<u64>,
    /// Whether the user knows that no versions are kept.
    has_told_failure: bool,
    versions: Arc<[KeptVersion]>,
    left_unsaved: Option<KeptVersion>,
    snapshot: Snapshot,
    findings: Arc<[Finding]>,
    checks: Work,
}

/// The open Project as the other threads get it.
#[derive(Debug, Default)]
struct Snapshot {
    project: Arc<Project>,
    /// The opening and the state of the editor that it shows.
    of: (u64, u64),
}

impl Default for Model {
    fn default() -> Self {
        Self {
            editor: Editor::new(Project::default()),
            opening: 0,
            file: None,
            access: ProjectAccess::Editable,
            name: None,
            // The file thread tells first which versions there are.
            jobs: 1,
            autosave: Autosave::default(),
            kept: None,
            has_told_failure: false,
            versions: Arc::default(),
            left_unsaved: None,
            snapshot: Snapshot::default(),
            findings: Arc::default(),
            checks: Work::Done,
        }
    }
}

impl Model {
    /// Takes a new snapshot if the Project has changed; returns it for the checks.
    pub(crate) fn refresh(&mut self) -> Option<Arc<Project>> {
        let of = (self.opening, self.editor.state());
        if self.snapshot.of == of {
            return None;
        }
        let project = Arc::new(self.editor.project().clone());
        self.checks = Work::Busy;
        self.snapshot = Snapshot { project, of };
        Some(Arc::clone(&self.snapshot.project))
    }

    /// Takes over what the checks found, unless the Project has changed since.
    pub(crate) fn checked(&mut self, project: &Arc<Project>, findings: Arc<[Finding]>) {
        if Arc::ptr_eq(project, &self.snapshot.project) {
            self.findings = findings;
            self.checks = Work::Done;
        }
    }

    /// The state as the window shows it.
    pub(crate) fn state(&self) -> ProjectState {
        ProjectState {
            project: Arc::clone(&self.snapshot.project),
            opening: self.opening,
            file: self.file.clone(),
            name: self.name.clone(),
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
            findings: Arc::clone(&self.findings),
            checks: self.checks,
            versions: Arc::clone(&self.versions),
            left_unsaved: self.left_unsaved.clone(),
        }
    }

    /// Does what the window asks for.
    pub(crate) fn request(&mut self, request: ProjectRequest) -> Reaction {
        let is_editable = self.access == ProjectAccess::Editable;
        let job = match request {
            ProjectRequest::New => {
                self.replace(Editor::new(Project::default()), None);
                Some(FileJob::Note(VersionNote::Left))
            }
            ProjectRequest::Open(file) => Some(FileJob::Read(file)),
            ProjectRequest::Save if is_editable => {
                self.file.clone().map(|file| self.write(file, None))
            }
            ProjectRequest::SaveAs(file) if self.access.allows_copy() => {
                let original = self.file.clone().filter(|_| !is_editable);
                Some(self.write(file, original))
            }
            ProjectRequest::Export {
                exporter,
                file,
                language,
            } if is_editable => Some(FileJob::Export(ExportJob {
                exporter,
                file,
                protected: self.file.clone(),
                language,
                project: Arc::clone(&self.snapshot.project),
            })),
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
            ProjectRequest::Autosave(autosave) => {
                self.autosave = autosave;
                Some(FileJob::Note(VersionNote::Autosave(autosave)))
            }
            ProjectRequest::OpenVersion(key) => {
                let mut versions = self.versions.iter();
                let version = versions.find(|version| version.key == key);
                version.cloned().map(FileJob::ReadVersion)
            }
            ProjectRequest::GiveUp(version) => Some(FileJob::Note(VersionNote::GivenUp(version))),
            ProjectRequest::Save
            | ProjectRequest::SaveAs(_)
            | ProjectRequest::Export { .. }
            | ProjectRequest::Edit(_)
            | _ => None,
        };
        self.jobs += usize::from(job.is_some());
        Reaction { job, message: None }
    }

    /// The time between two versions, or `None` while the user wants none.
    pub(crate) fn autosave_interval(&self) -> Option<Duration> {
        let minutes = self.autosave.interval.minutes().into();
        (self.autosave.switch == AutosaveSwitch::On).then(|| Duration::from_mins(minutes))
    }

    /// Keeps the unsaved changes that no version holds yet.
    pub(crate) fn autosave(&mut self) -> Option<FileJob> {
        if !self.editor.is_changed() {
            // The user took back what the last version holds.
            let kept = self.kept.take();
            return kept.map(|_| FileJob::Note(VersionNote::Undone));
        }
        let state = self.editor.state();
        if self.autosave.switch == AutosaveSwitch::Off || self.kept == Some(state) {
            return None;
        }
        self.kept = Some(state);
        Some(FileJob::Keep {
            file: self.file.clone(),
            name: self.project_name(),
            project: Box::new(self.editor.project().clone()),
            state,
        })
    }

    fn project_name(&self) -> Option<String> {
        self.file
            .as_ref()
            .map(file_stem)
            .or_else(|| self.name.clone())
    }

    /// Puts another Project in place of the open one.
    fn replace(&mut self, editor: Editor, file: Option<FileLocation>) {
        self.editor = editor;
        self.opening += 1;
        self.file = file;
        self.name = None;
        self.access = ProjectAccess::Editable;
        self.kept = None;
        self.findings = Arc::default();
    }

    fn write(&self, file: FileLocation, protected: Option<FileLocation>) -> FileJob {
        FileJob::Write {
            name: file_stem(&file),
            file,
            protected,
            project: Box::new(self.editor.project().clone()),
            state: self.editor.state(),
        }
    }

    /// Takes over what the file thread did; returns what the user has to know.
    pub(crate) fn file_done(
        &mut self,
        result: FileResult,
        versions: Arc<[KeptVersion]>,
    ) -> Reaction {
        self.versions = versions;
        let is_awaited = !matches!(result, FileResult::Kept(..));
        self.jobs = self.jobs.saturating_sub(is_awaited.into());
        let message = match result {
            FileResult::Started => {
                let mut versions = self.versions.iter();
                self.left_unsaved = versions.find(|version| version.is_unsaved).cloned();
                None
            }
            FileResult::Noted | FileResult::Exported(_, Ok(())) => None,
            FileResult::Exported(file, Err(problem)) => Some(ProjectMessage::NotExported(
                file.name(),
                save_problem(&problem),
            )),
            FileResult::Kept(_, Ok(())) => {
                self.has_told_failure = false;
                None
            }
            FileResult::Kept(state, Err(problem)) => {
                // The next attempt may succeed with the same state.
                self.kept = self.kept.filter(|kept| *kept != state);
                let is_told = mem::replace(&mut self.has_told_failure, true);
                (!is_told).then(|| ProjectMessage::NotKept(save_problem(&problem)))
            }
            FileResult::ReadVersion(version, Ok(opened)) => self.open_version(version, opened),
            FileResult::ReadVersion(version, Err(problem)) => Some(ProjectMessage::NotOpened(
                version.name.unwrap_or_default(),
                open_failure(problem),
            )),
            FileResult::Read(file, Ok(opened)) => self.open(file, opened),
            FileResult::Read(file, Err(problem)) => Some(ProjectMessage::NotOpened(
                file.name(),
                open_failure(problem),
            )),
            FileResult::Written(file, state, Ok(())) => {
                self.file = Some(file);
                self.access = ProjectAccess::Editable;
                self.editor.mark_saved(state);
                self.kept = None;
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
        self.replace(Editor::new(opened.scope), Some(file));
        self.limit(opened.access)
    }

    fn open_version(
        &mut self,
        version: KeptVersion,
        opened: Opened<Project>,
    ) -> Option<ProjectMessage> {
        self.replace(Editor::recovered(opened.scope), None);
        self.name = version.name;
        self.kept = version.is_unsaved.then(|| self.editor.state());
        self.limit(opened.access)
    }

    /// Limits what the user can do with the Project just opened; returns what there is to say.
    fn limit(&mut self, access: Access) -> Option<ProjectMessage> {
        self.access = match access {
            Access::Editable => return None,
            Access::ReadOnly(parts) => {
                ProjectAccess::ReadOnly(parts.into_iter().filter_map(missing_part).collect())
            }
        };
        Some(ProjectMessage::OpenedReadOnly)
    }
}

/// The name of the Project in `file`.
fn file_stem(file: &FileLocation) -> String {
    let stem = file.as_path().file_stem().unwrap_or_default();
    stem.to_string_lossy().into_owned()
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
        | FileProblem::Export(_)
        | FileProblem::NoExporter(_)
        | FileProblem::Versions(_)
        | FileProblem::Protected => OpenFailure::Unreadable,
    }
}

fn save_problem(problem: &FileProblem) -> SaveProblem {
    match problem {
        FileProblem::File(FileError::NotFound) => SaveProblem::NoFolder,
        FileProblem::File(FileError::Denied) => SaveProblem::Denied,
        FileProblem::File(FileError::NoSpace) => SaveProblem::NoSpace,
        FileProblem::Write(WriteError::TooLarge) => SaveProblem::TooLarge,
        FileProblem::Protected => SaveProblem::OwnFile,
        FileProblem::File(_)
        | FileProblem::Read(_)
        | FileProblem::Write(_)
        | FileProblem::Export(_)
        | FileProblem::NoExporter(_)
        | FileProblem::Versions(_) => SaveProblem::NotWritten,
    }
}
