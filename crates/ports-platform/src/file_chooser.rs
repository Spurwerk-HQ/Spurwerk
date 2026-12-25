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
    /// Whether a file is read or written.
    pub purpose: FilePurpose,
    /// The title of the dialog.
    pub title: String,
    /// The only kind of file that fits.
    pub kind: FileKind,
}

impl FileQuestion {
    /// The name that a dialog offers for a file to write: one that every platform takes, with the
    /// usual extension.
    #[must_use]
    pub fn offered_name(&self) -> Option<String> {
        let FilePurpose::Save { suggested_name } = &self.purpose else {
            return None;
        };
        let name = suggested_name.replace(FORBIDDEN, "-");
        Some(match self.kind.extensions.first() {
            Some(usual) => format!("{name}.{usual}"),
            None => name,
        })
    }

    /// The path of the file that the user means with `path`: one that is written gets the usual
    /// extension if it has another or none.
    #[must_use]
    pub fn completed(&self, path: &Path) -> PathBuf {
        let Some(usual) = self.kind.extensions.first() else {
            return path.to_owned();
        };
        let has_usual = path
            .extension()
            .is_some_and(|own| own.eq_ignore_ascii_case(usual));
        if self.purpose == FilePurpose::Open || has_usual {
            return path.to_owned();
        }
        let mut whole = path.as_os_str().to_owned();
        whole.push(".");
        whole.push(usual);
        PathBuf::from(whole)
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn question(purpose: FilePurpose, extensions: Vec<&'static str>) -> FileQuestion {
        FileQuestion {
            purpose,
            title: "Title".to_owned(),
            kind: FileKind {
                name: "Projects".to_owned(),
                extensions,
            },
        }
    }

    fn save(extensions: Vec<&'static str>) -> FileQuestion {
        let suggested_name = "Harbour: 1/87?".to_owned();
        question(FilePurpose::Save { suggested_name }, extensions)
    }

    #[test]
    fn a_name_that_no_platform_refuses_is_offered() {
        let offered = |question: FileQuestion| question.offered_name();
        let whole = Some("Harbour- 1-87-.spwk".to_owned());
        assert_eq!(offered(save(vec!["spwk", "zip"])), whole);
        let bare = Some("Harbour- 1-87-".to_owned());
        assert_eq!(offered(save(Vec::new())), bare);
        assert_eq!(offered(question(FilePurpose::Open, vec!["spwk"])), None);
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
        let read = question(FilePurpose::Open, vec!["spwk"]);
        for question in [save(Vec::new()), read] {
            assert_eq!(
                question.completed(Path::new("a.zip")),
                PathBuf::from("a.zip")
            );
        }
    }
}
