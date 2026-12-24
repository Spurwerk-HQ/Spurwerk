// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One open Project with its file, its undo history and what the checks found in it.

use std::sync::Arc;

use spwk_plan_check::api::Finding;
use spwk_ports_platform::api::FileLocation;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_ui::api::Changes;
use spwk_ui::api::OpenedProject;
use spwk_ui::api::ProjectAccess;
use spwk_ui::api::Work;

use crate::project_files::FileJob;
use crate::project_files::VersionNote;

/// An open Project.
#[derive(Debug)]
pub(crate) struct OpenProject {
    /// Tells it from every other Project that was open since the start.
    pub(super) opening: u64,
    pub(super) editor: Editor,
    pub(super) file: Option<FileLocation>,
    pub(super) access: ProjectAccess,
    /// What a Project without a file is called, if it had a name before.
    pub(super) name: Option<String>,
    /// The newest state that is kept as an earlier version, or was tried to be.
    pub(super) kept: Option<u64>,
    pub(super) snapshot: Snapshot,
    pub(super) findings: Arc<[Finding]>,
    pub(super) checks: Work,
}

/// The Project as the other threads get it.
#[derive(Debug, Default)]
pub(super) struct Snapshot {
    pub(super) project: Arc<Project>,
    /// The state of the editor that it shows, or `None` if it is outdated.
    pub(super) state: Option<u64>,
}

impl OpenProject {
    pub(super) fn new(opening: u64, editor: Editor, file: Option<FileLocation>) -> Self {
        Self {
            opening,
            editor,
            file,
            access: ProjectAccess::Editable,
            name: None,
            kept: None,
            snapshot: Snapshot::default(),
            findings: Arc::default(),
            checks: Work::Done,
        }
    }

    /// Whether the user has done nothing with it, so that another Project can take its place.
    pub(super) fn is_untouched(&self) -> bool {
        let edits = [self.editor.next_undo(), self.editor.next_redo()];
        self.file.is_none()
            && self.name.is_none()
            && self.access == ProjectAccess::Editable
            && !self.editor.is_changed()
            && edits.iter().all(Option::is_none)
    }

    /// Takes a new snapshot if the Project has changed; returns it for the checks.
    pub(super) fn refresh(&mut self) -> Option<Arc<Project>> {
        let state = Some(self.editor.state());
        if self.snapshot.state == state {
            return None;
        }
        let project = Arc::new(self.editor.project().clone());
        self.checks = Work::Busy;
        self.snapshot = Snapshot { project, state };
        Some(Arc::clone(&self.snapshot.project))
    }

    pub(super) fn changes(&self) -> Changes {
        if self.editor.is_changed() {
            Changes::Unsaved
        } else {
            Changes::None
        }
    }

    /// The Project as one of several.
    pub(super) fn describe(&self) -> OpenedProject {
        OpenedProject {
            opening: self.opening,
            file: self.file.clone(),
            name: self.name.clone(),
            changes: self.changes(),
        }
    }

    /// Keeps the unsaved changes that no version holds yet, if versions are wanted.
    pub(super) fn autosave(&mut self, is_wanted: bool) -> Option<FileJob> {
        let opening = self.opening;
        if !self.editor.is_changed() {
            // The user took back what the last version holds.
            let kept = self.kept.take();
            return kept.map(|_| FileJob::Note(VersionNote::Undone(opening)));
        }
        let state = self.editor.state();
        if !is_wanted || self.kept == Some(state) {
            return None;
        }
        self.kept = Some(state);
        Some(FileJob::Keep {
            opening,
            file: self.file.clone(),
            name: self.file_name().or_else(|| self.name.clone()),
            project: Box::new(self.editor.project().clone()),
            state,
        })
    }

    fn file_name(&self) -> Option<String> {
        self.file.as_ref().map(file_stem)
    }
}

/// The name of the Project in `file`.
pub(super) fn file_stem(file: &FileLocation) -> String {
    let stem = file.as_path().file_stem().unwrap_or_default();
    stem.to_string_lossy().into_owned()
}
