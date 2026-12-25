// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Collection with its undo history, as the model thread owns it (04 §5.1).

use std::mem;
use std::sync::Arc;

use spwk_collection::api::Collection;
use spwk_collection::api::CollectionCommand;
use spwk_collection::api::CollectionEditor;
use spwk_store_collection::api::CollectionProblem;
use spwk_ui::api::Changes;
use spwk_ui::api::CollectionAccess;
use spwk_ui::api::CollectionFault;
use spwk_ui::api::CollectionNotice;
use spwk_ui::api::CollectionRequest;
use spwk_ui::api::CollectionState;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectNotice;
use spwk_ui::api::VersionKey;

use super::Reaction;
use super::problems::save_problem;
use crate::collection_keeper::CollectionJob;
use crate::collection_keeper::FoundCollection;
use crate::collection_keeper::RecoveredCollection;
use crate::file_problem::FileProblem;
use crate::project_files::FileJob;

/// The Collection and what is known about its file.
#[derive(Debug, Default)]
pub(super) struct OpenCollection {
    editor: CollectionEditor,
    access: CollectionAccess,
    /// The newest state that is kept as an earlier version, or was tried to be.
    kept: Option<u64>,
    /// Whether the user knows that no versions are kept at the moment.
    has_told_failure: bool,
    snapshot: Arc<Collection>,
    versions: Arc<[KeptVersion]>,
    left_unsaved: Option<KeptVersion>,
}

impl OpenCollection {
    /// Takes over what the file thread found when it began; returns what the user has to know.
    pub(super) fn found(&mut self, found: FoundCollection) -> Option<CollectionNotice> {
        self.editor = CollectionEditor::new(found.collection);
        self.refresh();
        let Some(problem) = found.problem else {
            let mut versions = self.versions.iter();
            self.left_unsaved = versions.find(|version| version.is_unsaved).cloned();
            return None;
        };
        let fault = match problem {
            CollectionProblem::OtherVersion => CollectionFault::OtherVersion,
            CollectionProblem::File(_) => CollectionFault::Unreachable,
            CollectionProblem::Damaged | _ => CollectionFault::Damaged,
        };
        self.access = CollectionAccess::ReadOnly(fault);
        Some(CollectionNotice::ReadOnly(fault))
    }

    pub(super) fn set_versions(&mut self, versions: Arc<[KeptVersion]>) {
        self.versions = versions;
    }

    /// The state as the window shows it.
    pub(super) fn state(&self) -> CollectionState {
        CollectionState {
            collection: Arc::clone(&self.snapshot),
            access: self.access,
            changes: if self.editor.is_changed() {
                Changes::Unsaved
            } else {
                Changes::None
            },
            undo: self.editor.next_undo(),
            redo: self.editor.next_redo(),
            versions: Arc::clone(&self.versions),
            left_unsaved: self.left_unsaved.clone(),
        }
    }

    /// Does what the window asks for, as far as the file allows it.
    pub(super) fn request(&mut self, request: CollectionRequest) -> Reaction {
        let is_recovery = matches!(request, CollectionRequest::Recover);
        let is_possible = match self.access {
            CollectionAccess::Editable => !is_recovery,
            CollectionAccess::ReadOnly(CollectionFault::Damaged) => is_recovery,
            CollectionAccess::ReadOnly(_) => false,
        };
        if !is_possible {
            return Reaction::default();
        }
        let mut refused = None;
        let job = match request {
            CollectionRequest::Execute(command) => {
                refused = self.execute(command);
                None
            }
            CollectionRequest::Undo => {
                self.editor.undo();
                None
            }
            CollectionRequest::Redo => {
                self.editor.redo();
                None
            }
            CollectionRequest::Save => self.save(),
            CollectionRequest::OpenVersion(key) => {
                let version = self.version(key);
                version.map(|version| FileJob::Collection(CollectionJob::ReadVersion(version)))
            }
            CollectionRequest::GiveUp(key) => Some(FileJob::Collection(CollectionJob::GiveUp(key))),
            CollectionRequest::Recover => Some(FileJob::Collection(CollectionJob::Recover)),
        };
        self.refresh();
        Reaction {
            jobs: job.into_iter().collect(),
            messages: refused.map(told).into_iter().collect(),
        }
    }

    /// Writes the changes that the file does not hold, if there are any.
    pub(super) fn save(&self) -> Option<FileJob> {
        let is_wanted = self.access == CollectionAccess::Editable && self.editor.is_changed();
        is_wanted.then(|| {
            let (collection, state) = (self.editor.collection().clone(), self.editor.state());
            FileJob::Collection(CollectionJob::Save(collection, state))
        })
    }

    /// Keeps the unsaved changes that no version holds yet, if versions are wanted.
    pub(super) fn autosave(&mut self, is_wanted: bool) -> Option<FileJob> {
        if !self.editor.is_changed() {
            // The user took back what the last version holds.
            let kept = self.kept.take();
            return kept.map(|_| FileJob::Collection(CollectionJob::Undone));
        }
        let state = self.editor.state();
        if !is_wanted || self.kept == Some(state) {
            return None;
        }
        self.kept = Some(state);
        let collection = self.editor.collection().clone();
        Some(FileJob::Collection(CollectionJob::Keep(collection, state)))
    }

    /// Notes that the changes are saved or not wanted, because the program ends.
    pub(super) fn leave(&mut self) {
        self.editor.mark_saved(self.editor.state());
        self.kept = None;
    }

    /// Notes whether the state with this number was written; returns what the user has to know.
    pub(super) fn saved(
        &mut self,
        state: u64,
        result: Result<(), FileProblem>,
    ) -> Option<CollectionNotice> {
        if let Err(problem) = result {
            return Some(CollectionNotice::NotSaved(save_problem(&problem)));
        }
        self.editor.mark_saved(state);
        self.kept = None;
        None
    }

    /// Notes whether the state with this number is kept; returns what the user has to know.
    pub(super) fn kept(
        &mut self,
        state: u64,
        result: Result<(), FileProblem>,
    ) -> Option<CollectionNotice> {
        let Err(problem) = result else {
            self.has_told_failure = false;
            return None;
        };
        // The next attempt may succeed with the same state.
        self.kept = self.kept.filter(|kept| *kept != state);
        let is_told = mem::replace(&mut self.has_told_failure, true);
        (!is_told).then(|| CollectionNotice::NotKept(save_problem(&problem)))
    }

    /// Puts an earlier version in the place of everything, or says why not.
    pub(super) fn restore(
        &mut self,
        version: &KeptVersion,
        read: Result<Collection, FileProblem>,
    ) -> Option<CollectionNotice> {
        let Ok(collection) = read else {
            return Some(CollectionNotice::VersionNotOpened);
        };
        let refused = self.execute(CollectionCommand::RestoreVersion(collection));
        self.kept = version.is_unsaved.then(|| self.editor.state());
        self.refresh();
        refused
    }

    /// Takes over what replaced the damaged file; returns what the user has to know.
    pub(super) fn recovered(
        &mut self,
        result: Result<RecoveredCollection, FileProblem>,
    ) -> ProjectMessage {
        match result {
            Ok(recovered) => {
                self.editor = CollectionEditor::new(recovered.collection);
                self.access = CollectionAccess::Editable;
                self.refresh();
                ProjectMessage::CollectionRecovered(recovered.version)
            }
            Err(problem) => told(CollectionNotice::NotRecovered(save_problem(&problem))),
        }
    }

    fn execute(&mut self, command: CollectionCommand) -> Option<CollectionNotice> {
        let refused = self.editor.execute(command).err();
        refused.map(CollectionNotice::Refused)
    }

    fn version(&self, key: VersionKey) -> Option<KeptVersion> {
        let mut versions = self.versions.iter();
        versions.find(|version| version.key == key).cloned()
    }

    /// Takes a new snapshot if the Collection has changed.
    fn refresh(&mut self) {
        if *self.snapshot != *self.editor.collection() {
            self.snapshot = Arc::new(self.editor.collection().clone());
        }
    }
}

/// Tells the user about the Collection.
pub(super) fn told(notice: CollectionNotice) -> ProjectMessage {
    ProjectNotice::Collection(notice).into()
}
