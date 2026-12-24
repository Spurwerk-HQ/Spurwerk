// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The open Project as the window sees it, and what the window asks of it (04 §5.1).

use std::fmt::Debug;
use std::sync::Arc;

use spwk_ports_platform::api::FileLocation;
use spwk_project::api::Command;
use spwk_project::api::EditSummary;
use spwk_project::api::Project;

/// Holds the open Project outside the window's thread. No call waits.
pub trait ProjectDesk: Debug {
    /// Asks for something to be done after everything asked before.
    fn ask(&mut self, request: ProjectRequest);

    /// The newest state.
    fn state(&mut self) -> &ProjectState;

    /// The next message for the user, each only once.
    fn take_message(&mut self) -> Option<ProjectMessage>;
}

/// What the window asks for.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ProjectRequest {
    /// Puts a new, empty Project in place of the open one.
    New,
    /// Puts the Project of a file in place of the open one.
    Open(FileLocation),
    /// Writes the Project over its file.
    Save,
    /// Writes the Project into another file, which then is its file.
    SaveAs(FileLocation),
    /// Edits the Project.
    Edit(Command),
    /// Undoes the last edit.
    Undo,
    /// Does the last undone edit again.
    Redo,
}

/// The open Project at one moment.
#[derive(Clone, Debug, Default)]
pub struct ProjectState {
    /// The Project, a new one after every edit.
    pub project: Arc<Project>,
    /// Counts the Projects that took the place of another.
    pub opening: u64,
    /// Its file, if there is one.
    pub file: Option<FileLocation>,
    /// What the user can do with it.
    pub access: ProjectAccess,
    /// Whether it differs from its file.
    pub changes: Changes,
    /// The edit that can be undone.
    pub undo: Option<EditSummary>,
    /// The edit that can be done again.
    pub redo: Option<EditSummary>,
    /// Whether something that was asked for is still going on.
    pub work: Work,
}

/// Whether a Project differs from its file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Changes {
    /// The file holds everything, or there is nothing to hold yet.
    #[default]
    None,
    /// Closing the Project would lose something.
    Unsaved,
}

/// Whether something that was asked for is still going on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Work {
    /// Everything is done.
    #[default]
    Done,
    /// The state may still change on its own.
    Busy,
}

/// What the user can do with a Project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ProjectAccess {
    /// Change it and save it.
    #[default]
    Editable,
    /// Only look at it, because these parts are missing. Without any, the file as a whole holds
    /// something that only a newer version knows.
    ReadOnly(Vec<MissingPart>),
}

impl ProjectAccess {
    /// Whether what was read may go into another file: only where nothing that a newer version
    /// wrote would be lost.
    #[must_use]
    pub fn allows_copy(&self) -> bool {
        match self {
            Self::Editable => true,
            Self::ReadOnly(missing) => {
                let is_damaged = |part: &MissingPart| part.reason == MissingReason::Damaged;
                !missing.is_empty() && missing.iter().all(is_damaged)
            }
        }
    }
}

/// A part of the file that could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissingPart {
    /// The part.
    pub part: ProjectPart,
    /// Why it is missing.
    pub reason: MissingReason,
}

/// A part of a Project's file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProjectPart {
    /// The settings of the Project.
    Settings,
    /// The articles that the Project uses.
    Articles,
    /// The track plan.
    Track,
}

/// Why a part is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingReason {
    /// The part is damaged.
    Damaged,
    /// A newer version of the program wrote it.
    Newer,
}

/// Something that the user has to know.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProjectMessage {
    /// The Project was opened, but can only be looked at.
    OpenedReadOnly,
    /// The file with this name was not opened; the Project before it stays.
    NotOpened(String, OpenFailure),
    /// The file with this name was not written.
    NotSaved(String, SaveProblem),
}

/// Why a file was not opened.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OpenFailure {
    /// There is no such file.
    Missing,
    /// The file is protected.
    Denied,
    /// The file is larger than a Project's file can be.
    TooLarge,
    /// The file is no Project or incomplete.
    NoProject,
    /// The file breaks a rule of the format.
    Broken,
    /// A pre-release with this version wrote the file.
    OtherPreRelease(String),
    /// A newer version wrote the file.
    Newer,
    /// The platform cannot read the file.
    Unreadable,
}

/// Why a file was not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SaveProblem {
    /// The folder is missing.
    NoFolder,
    /// The file or its folder is protected.
    Denied,
    /// The disk is full.
    NoSpace,
    /// The Project is larger than its file may be.
    TooLarge,
    /// The copy of a damaged file would replace that file.
    DamagedOriginal,
    /// The platform cannot write the file.
    NotWritten,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_never_loses_what_a_newer_version_wrote() {
        let missing = |reasons: &[MissingReason]| {
            let part = |reason: &MissingReason| MissingPart {
                part: ProjectPart::Track,
                reason: *reason,
            };
            ProjectAccess::ReadOnly(reasons.iter().map(part).collect())
        };
        let (damaged, newer) = (MissingReason::Damaged, MissingReason::Newer);
        assert!(ProjectAccess::Editable.allows_copy());
        assert!(missing(&[damaged]).allows_copy());
        assert!(!missing(&[]).allows_copy());
        assert!(!missing(&[damaged, newer]).allows_copy());
    }
}
