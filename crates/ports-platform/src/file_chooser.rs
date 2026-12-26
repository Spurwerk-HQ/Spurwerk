// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Asking the user for a file in the dialog of the platform.

use std::fmt::Debug;
use std::path::Path;
use std::path::PathBuf;

use crate::file::FileLocation;

/// Letters that a name must not have on one of the platforms.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// What the user is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileQuestion {
    /// Whether something is read or written.
    pub purpose: FilePurpose,
    /// The title of the dialog.
    pub title: String,
}

impl FileQuestion {
    /// The name that a dialog offers for something new: one that every platform takes, and with the
    /// usual extension for a file.
    #[must_use]
    pub fn offered_name(&self) -> Option<String> {
        let (FilePurpose::Save { suggested_name, .. } | FilePurpose::NewFolder { suggested_name }) =
            &self.purpose
        else {
            return None;
        };
        let name = suggested_name.replace(FORBIDDEN, "-");
        Some(match self.purpose.usual_extension() {
            Some(usual) => format!("{name}.{usual}"),
            None => name,
        })
    }

    /// The path that the user means with `path`: a file that is written gets the usual extension if
    /// it has another or none.
    #[must_use]
    pub fn completed(&self, path: &Path) -> PathBuf {
        let (FilePurpose::Save { .. }, Some(usual)) =
            (&self.purpose, self.purpose.usual_extension())
        else {
            return path.to_owned();
        };
        let has_usual = path
            .extension()
            .is_some_and(|own| own.eq_ignore_ascii_case(usual));
        if has_usual {
            return path.to_owned();
        }
        let mut whole = path.as_os_str().to_owned();
        whole.push(".");
        whole.push(usual);
        PathBuf::from(whole)
    }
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

    fn usual_extension(&self) -> Option<&'static str> {
        self.kind()?.extensions.first().copied()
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

#[cfg(test)]
mod tests {
    use super::*;

    fn question(purpose: FilePurpose) -> FileQuestion {
        FileQuestion {
            purpose,
            title: "Title".to_owned(),
        }
    }

    fn kind(extensions: Vec<&'static str>) -> FileKind {
        FileKind {
            name: "Projects".to_owned(),
            extensions,
        }
    }

    fn save(extensions: Vec<&'static str>) -> FileQuestion {
        question(FilePurpose::Save {
            kind: kind(extensions),
            suggested_name: "Harbour: 1/87?".to_owned(),
        })
    }

    fn new_folder() -> FileQuestion {
        let suggested_name = "a/b".to_owned();
        question(FilePurpose::NewFolder { suggested_name })
    }

    #[test]
    fn a_name_that_no_platform_refuses_is_offered() {
        let open = question(FilePurpose::Open(kind(vec!["spwk"])));
        for (question, expected) in [
            (save(vec!["spwk", "zip"]), Some("Harbour- 1-87-.spwk")),
            (save(Vec::new()), Some("Harbour- 1-87-")),
            (new_folder(), Some("a-b")),
            (open, None),
            (question(FilePurpose::Folder), None),
        ] {
            assert_eq!(question.offered_name().as_deref(), expected);
        }
    }

    #[test]
    fn a_written_file_gets_the_usual_extension() {
        let written = save(vec!["spwk", "zip"]);
        for (path, expected) in [
            ("a", "a.spwk"),
            ("a.SPWK", "a.SPWK"),
            ("a 2.0", "a 2.0.spwk"),
            ("a.zip", "a.zip.spwk"),
        ] {
            assert_eq!(written.completed(Path::new(path)), PathBuf::from(expected));
        }
        let read = question(FilePurpose::Open(kind(vec!["spwk"])));
        for question in [save(Vec::new()), read, new_folder()] {
            assert_eq!(
                question.completed(Path::new("a.zip")),
                PathBuf::from("a.zip")
            );
        }
    }
}
