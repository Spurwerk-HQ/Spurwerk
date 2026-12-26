// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a dialog for files offers first, and what becomes of the answer.

use std::path::Path;
use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;

/// What a dialog offers before the user changes anything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FileOffer {
    /// The folder, or `None` for the one that the platform chooses.
    pub folder: Option<PathBuf>,
    /// The name of a file to write.
    pub name: Option<String>,
}

/// What becomes of a path that the user chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Settled {
    Chosen(FileLocation),
    /// The file with the extension that belongs to it exists, and the user has not agreed to
    /// replacing it.
    AskAgain(FileOffer),
}

impl FileOffer {
    /// What the dialog for `question` offers first.
    pub(crate) fn new(question: &FileQuestion) -> Self {
        let name = match &question.purpose {
            FilePurpose::Open => None,
            FilePurpose::Save { suggested_name } => {
                Some(format!("{suggested_name}.{}", question.kind.extension))
            }
        };
        Self { folder: None, name }
    }
}

/// Gives a file to write the extension of `question`, which some dialogs leave to the program.
pub(crate) fn settle(question: &FileQuestion, path: PathBuf) -> Settled {
    let expected = question.kind.extension;
    let extension = path.extension();
    let has_extension = extension.is_some_and(|own| own.eq_ignore_ascii_case(expected));
    if question.purpose == FilePurpose::Open || has_extension {
        return Settled::Chosen(FileLocation::new(path));
    }
    let mut whole = path.into_os_string();
    whole.push(".");
    whole.push(expected);
    let path = PathBuf::from(whole);
    if !path.exists() {
        return Settled::Chosen(FileLocation::new(path));
    }
    let name = path.file_name();
    Settled::AskAgain(FileOffer {
        folder: path.parent().map(Path::to_owned),
        name: name.map(|name| name.to_string_lossy().into_owned()),
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use spwk_ports_platform::api::FileKind;
    use spwk_testkit::api::TestFolder;

    use super::*;

    fn question(purpose: FilePurpose) -> FileQuestion {
        FileQuestion {
            purpose,
            title: "Save Project".to_owned(),
            kind: FileKind {
                name: "Projects".to_owned(),
                extension: "spwk",
            },
        }
    }

    fn save() -> FileQuestion {
        question(FilePurpose::Save {
            suggested_name: "Harbour 2.0".to_owned(),
        })
    }

    #[test]
    fn a_file_to_write_is_offered_with_its_extension() {
        let offer = FileOffer::new(&save());
        assert_eq!(offer.name.as_deref(), Some("Harbour 2.0.spwk"));
        let nothing = FileOffer::new(&question(FilePurpose::Open));
        assert_eq!(nothing, FileOffer::default());
    }

    #[test]
    fn a_file_to_write_gets_its_extension_and_one_to_read_stays() {
        let folder = TestFolder::new();
        let path = |name| folder.location(name).as_path().to_owned();
        let settled = |question: &FileQuestion, name| settle(question, path(name));
        let chosen = |name| Settled::Chosen(folder.location(name));
        assert_eq!(settled(&save(), "a.SPWK"), chosen("a.SPWK"));
        assert_eq!(settled(&save(), "a 2.0"), chosen("a 2.0.spwk"));
        let open = question(FilePurpose::Open);
        assert_eq!(settled(&open, "a.zip"), chosen("a.zip"));
    }

    #[test]
    fn a_file_that_the_user_did_not_see_is_not_replaced_unasked() {
        let folder = TestFolder::new();
        let existing = folder.location("a.spwk");
        fs::write(existing.as_path(), "").unwrap();
        let typed = folder.location("a");
        let settled = settle(&save(), typed.as_path().to_owned());
        let again = FileOffer {
            folder: existing.as_path().parent().map(Path::to_owned),
            name: Some("a.spwk".to_owned()),
        };
        assert_eq!(settled, Settled::AskAgain(again));
    }
}
