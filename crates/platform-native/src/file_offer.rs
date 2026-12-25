// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a dialog for files offers first, and what becomes of the answer.

use std::iter;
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
        // A new folder is named after the dialog, which asks for the folder around it.
        let is_file = question.purpose.kind().is_some();
        Self {
            folder: None,
            name: question.offered_name().filter(|_| is_file),
        }
    }
}

/// Gives a file to write the extension of `question`, which some dialogs leave to the program, and
/// finds a place for a new folder in the folder that the user chose.
pub(crate) fn settle(question: &FileQuestion, chosen: &Path) -> Settled {
    if let (FilePurpose::NewFolder { .. }, Some(name)) =
        (&question.purpose, question.offered_name())
    {
        return Settled::Chosen(FileLocation::new(free_place(chosen, &name)));
    }
    let path = question.completed(chosen);
    if path == chosen || !path.exists() {
        return Settled::Chosen(FileLocation::new(path));
    }
    let name = path.file_name();
    Settled::AskAgain(FileOffer {
        folder: path.parent().map(Path::to_owned),
        name: name.map(|name| name.to_string_lossy().into_owned()),
    })
}

/// A place in `folder` where nothing is: `name`, with a number behind it if that is taken.
fn free_place(folder: &Path, name: &str) -> PathBuf {
    let plain = folder.join(name);
    let numbered = (2_u32..).map(|number| folder.join(format!("{name} {number}")));
    let mut places = iter::once(plain.clone()).chain(numbered);
    places.find(|place| !place.exists()).unwrap_or(plain)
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
        }
    }

    fn projects() -> FileKind {
        FileKind {
            name: "Projects".to_owned(),
            extensions: vec!["spwk"],
        }
    }

    fn save() -> FileQuestion {
        question(FilePurpose::Save {
            kind: projects(),
            suggested_name: "Harbour 2.0".to_owned(),
        })
    }

    #[test]
    fn a_file_to_write_is_offered_with_its_extension() {
        let offer = FileOffer::new(&save());
        assert_eq!(offer.name.as_deref(), Some("Harbour 2.0.spwk"));
        let nothing = FileOffer::new(&question(FilePurpose::Open(projects())));
        assert_eq!(nothing, FileOffer::default());
    }

    #[test]
    fn a_file_to_write_gets_its_extension_and_one_to_read_stays() {
        let folder = TestFolder::new();
        let path = |name| folder.location(name).as_path().to_owned();
        let settled = |question: &FileQuestion, name| settle(question, &path(name));
        let chosen = |name| Settled::Chosen(folder.location(name));
        assert_eq!(settled(&save(), "a.SPWK"), chosen("a.SPWK"));
        assert_eq!(settled(&save(), "a 2.0"), chosen("a 2.0.spwk"));
        let open = question(FilePurpose::Open(projects()));
        assert_eq!(settled(&open, "a.zip"), chosen("a.zip"));
    }

    #[test]
    fn a_file_that_the_user_did_not_see_is_not_replaced_unasked() {
        let folder = TestFolder::new();
        let existing = folder.location("a.spwk");
        fs::write(existing.as_path(), "").unwrap();
        let typed = folder.location("a");
        let settled = settle(&save(), typed.as_path());
        let again = FileOffer {
            folder: existing.as_path().parent().map(Path::to_owned),
            name: Some("a.spwk".to_owned()),
        };
        assert_eq!(settled, Settled::AskAgain(again));
    }

    #[test]
    fn a_new_folder_gets_a_free_place_in_the_chosen_one() {
        let folder = TestFolder::new();
        let question = question(FilePurpose::NewFolder {
            suggested_name: "my-theme".to_owned(),
        });
        for expected in ["my-theme", "my-theme 2", "my-theme 3"] {
            let place = folder.location(expected);
            let parent = place.as_path().parent().unwrap();
            assert_eq!(settle(&question, parent), Settled::Chosen(place.clone()));
            fs::create_dir(place.as_path()).unwrap();
        }
    }
}
