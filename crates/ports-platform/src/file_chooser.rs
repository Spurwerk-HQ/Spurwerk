// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Asking the user for a file in the dialog of the platform.

use std::fmt::Debug;

use crate::file::FileLocation;

/// What the user is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileQuestion {
    /// Whether something is read or written.
    pub purpose: FilePurpose,
    /// The title of the dialog.
    pub title: String,
}

/// What happens at the place that the user chooses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilePurpose {
    /// A file of this kind is read, so it has to exist.
    Open(FileKind),
    /// A file is written; the user agrees in the dialog to replacing one.
    Save {
        /// The kind of the file.
        kind: FileKind,
        /// The name offered first, without the extension.
        suggested_name: String,
    },
    /// A folder is made, so nothing may be at its place.
    NewFolder {
        /// The name offered first.
        suggested_name: String,
    },
    /// Files are read or written in a folder, so it has to exist.
    Folder,
}

impl FilePurpose {
    /// The only kind of file that fits, or `None` for a folder.
    #[must_use]
    pub const fn kind(&self) -> Option<&FileKind> {
        match self {
            Self::Open(kind) | Self::Save { kind, .. } => Some(kind),
            Self::NewFolder { .. } | Self::Folder => None,
        }
    }
}

/// A kind of file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileKind {
    /// What the user calls such files.
    pub name: String,
    /// The extensions without their dot, the usual one first; without any, every file fits.
    pub extensions: Vec<&'static str>,
}

/// What the user answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileAnswer {
    /// The dialog is still open.
    Waiting,
    /// The user chose no file.
    Cancelled,
    /// The user chose this place, which has the usual extension of the question, if that names one, when
    /// a file is written.
    Chosen(FileLocation),
    /// The platform shows no dialog.
    Failed,
}

/// Shows one dialog for files at a time.
pub trait FileChooser: Debug {
    /// Opens the dialog and returns at once.
    fn ask(&mut self, question: FileQuestion);

    /// What became of the last question.
    fn answer(&mut self) -> FileAnswer;
}
