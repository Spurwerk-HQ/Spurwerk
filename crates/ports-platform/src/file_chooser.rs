// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Asking the user for a file in the dialog of the platform.

use std::fmt::Debug;

use crate::file::FileLocation;

/// What the user is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileQuestion {
    /// Whether a file is read or written.
    pub purpose: FilePurpose,
    /// The title of the dialog.
    pub title: String,
    /// The only kind of file that fits.
    pub kind: FileKind,
}

/// What happens with the file that the user chooses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilePurpose {
    /// It is read, so it has to exist.
    Open,
    /// It is written; the user agrees in the dialog to replacing a file.
    Save {
        /// The name offered first, without the extension.
        suggested_name: String,
    },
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
    /// The user chose this file, which has the usual extension of the question, if that names one, when
    /// it is written.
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
