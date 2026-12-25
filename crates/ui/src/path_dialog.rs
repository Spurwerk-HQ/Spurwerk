// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Our own dialog for a file, whose path the user types or pastes (design system 13 §14).

use std::fmt::Debug;
use std::path::MAIN_SEPARATOR_STR;
use std::path::PathBuf;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_ports_platform::api::Place;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::TextField;

/// Letters that a name must not have on one of the platforms.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// Tells what there is on the disk without waiting for it.
pub trait Places: Debug {
    /// The folder of the user, where a first file is suggested.
    fn home(&self) -> Option<FileLocation>;

    /// Begins to look at `place` and returns at once.
    fn look(&mut self, place: FileLocation);

    /// What there is at the last place, or `None` while that is not known.
    fn found(&mut self) -> Option<Result<Place, FileError>>;
}

/// The path so far and what is the matter with it.
#[derive(Clone, Debug)]
pub(crate) struct PathDialog {
    path: String,
    trouble: Option<Trouble>,
    step: Step,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    /// The user edits the path.
    Editing,
    /// Waits to know what is at this place.
    Looking(FileLocation),
    /// Asks whether this file may be replaced.
    Replacing(FileLocation),
}

/// Why a path is no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trouble {
    NotWhole,
    NoFile,
    NoFolder,
    IsFolder,
    IsTaken,
    Denied,
    Unreachable,
}

impl PathDialog {
    /// A dialog that suggests a file in `folder`.
    pub(crate) fn new(question: &FileQuestion, folder: Option<PathBuf>) -> Self {
        let folder = folder.map(|folder| folder.join("").display().to_string());
        let name = match &question.purpose {
            FilePurpose::Open(_) | FilePurpose::Folder => String::new(),
            FilePurpose::Save {
                kind,
                suggested_name,
            } => {
                let name = suggested_name.replace(FORBIDDEN, "-");
                match kind.extensions.first() {
                    Some(extension) => format!("{name}.{extension}"),
                    None => name,
                }
            }
            FilePurpose::NewFolder { suggested_name } => suggested_name.replace(FORBIDDEN, "-"),
        };
        Self {
            path: folder.unwrap_or_default() + &name,
            trouble: None,
            step: Step::Editing,
        }
    }

    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        look: (&Kit, &Translator),
        question: &FileQuestion,
        places: &mut dyn Places,
    ) -> FileAnswer {
        if let Step::Looking(place) = &self.step
            && let Some(found) = places.found()
        {
            let place = place.clone();
            self.step = Step::Editing;
            match judge(found, &question.purpose) {
                Ok(Verdict::Fits) => return FileAnswer::Chosen(place),
                Ok(Verdict::Replaces) => self.step = Step::Replacing(place),
                Err(trouble) => self.trouble = Some(trouble),
            }
        }
        if let Step::Replacing(place) = &self.step {
            let place = place.clone();
            return match ask_to_replace(ui, look, &place) {
                DialogOutcome::Open => FileAnswer::Waiting,
                DialogOutcome::Cancelled => {
                    self.step = Step::Editing;
                    ui.request_repaint();
                    FileAnswer::Waiting
                }
                DialogOutcome::Chosen(()) => FileAnswer::Chosen(place),
            };
        }
        match self.ask(ui, look, question) {
            DialogOutcome::Open => {}
            DialogOutcome::Cancelled => return FileAnswer::Cancelled,
            DialogOutcome::Chosen(()) => {
                match place(&self.path, question) {
                    Some(place) => {
                        places.look(place.clone());
                        self.step = Step::Looking(place);
                    }
                    None => self.trouble = Some(Trouble::NotWhole),
                }
                ui.request_repaint();
            }
        }
        FileAnswer::Waiting
    }

    fn ask(
        &mut self,
        ui: &Ui,
        (kit, translator): (&Kit, &Translator),
        question: &FileQuestion,
    ) -> DialogOutcome<()> {
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let label = translator.text(match question.purpose {
            FilePurpose::Open(_) | FilePurpose::Save { .. } => MessageId::new("path-dialog-path"),
            FilePurpose::NewFolder { .. } => MessageId::new("path-dialog-folder"),
            FilePurpose::Folder => MessageId::new("path-dialog-existing-folder"),
        });
        let hint = translator.text(MessageId::new("path-dialog-hint"));
        let trouble = self.trouble.map(|trouble| translator.text(trouble.text()));
        let action = translator.text(match question.purpose {
            FilePurpose::Open(_) => MessageId::new("path-dialog-open"),
            FilePurpose::Folder => MessageId::new("path-dialog-choose"),
            FilePurpose::Save { .. } | FilePurpose::NewFolder { .. } => {
                MessageId::new("path-dialog-save")
            }
        });
        let dialog = Dialog::new("path-dialog", &question.title, &cancel);
        let dialog = dialog.action(ActionKind::Default, &action, ());
        dialog.show(ui, kit, |ui| {
            let field = TextField::new("path", &label).hint(&hint);
            let field = field.error(trouble.as_deref());
            if let Some(path) = field.show(ui, kit, &self.path) {
                self.path = path;
                self.trouble = None;
                self.step = Step::Editing;
            }
        })
    }
}

impl Trouble {
    const fn text(self) -> MessageId {
        match self {
            Self::NotWhole => MessageId::new("path-dialog-not-whole"),
            Self::NoFile => MessageId::new("path-dialog-no-file"),
            Self::NoFolder => MessageId::new("path-dialog-no-folder"),
            Self::IsFolder => MessageId::new("path-dialog-is-folder"),
            Self::IsTaken => MessageId::new("path-dialog-is-taken"),
            Self::Denied => MessageId::new("path-dialog-denied"),
            Self::Unreachable => MessageId::new("path-dialog-unreachable"),
        }
    }
}

/// What a place means for a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Fits,
    /// The file there would be replaced.
    Replaces,
}

fn judge(found: Result<Place, FileError>, purpose: &FilePurpose) -> Result<Verdict, Trouble> {
    match (found, purpose) {
        (Ok(Place::File), FilePurpose::Open(_))
        | (Ok(Place::Folder), FilePurpose::Folder)
        | (Ok(Place::Free), FilePurpose::Save { .. } | FilePurpose::NewFolder { .. }) => {
            Ok(Verdict::Fits)
        }
        (Ok(Place::File), FilePurpose::Save { .. }) => Ok(Verdict::Replaces),
        (Ok(Place::File | Place::Folder), FilePurpose::NewFolder { .. }) => Err(Trouble::IsTaken),
        (Ok(Place::Free) | Err(FileError::NotFound), FilePurpose::Open(_)) => Err(Trouble::NoFile),
        (Ok(Place::File | Place::Free), FilePurpose::Folder)
        | (
            Err(FileError::NotFound),
            FilePurpose::Save { .. } | FilePurpose::NewFolder { .. } | FilePurpose::Folder,
        ) => Err(Trouble::NoFolder),
        (Ok(Place::Folder), _) => Err(Trouble::IsFolder),
        (Err(FileError::Denied), _) => Err(Trouble::Denied),
        (Err(_), _) => Err(Trouble::Unreachable),
    }
}

/// The place that `path` names, or `None` where it is not a whole path.
///
/// Quotation marks around it, as Windows copies a path, do not count. A file that is written gets
/// the extension of the question.
fn place(path: &str, question: &FileQuestion) -> Option<FileLocation> {
    let path = path.trim();
    let unquoted = path
        .strip_prefix('"')
        .and_then(|path| path.strip_suffix('"'));
    let path = unquoted.unwrap_or(path);
    let mut whole = PathBuf::from(path);
    if !whole.is_absolute() {
        return None;
    }
    let is_folder = path.ends_with(['/', MAIN_SEPARATOR_STR.chars().next()?]);
    if let FilePurpose::Save { kind, .. } = &question.purpose
        && let Some(extension) = kind.extensions.first()
        && !is_folder
        && !whole
            .extension()
            .is_some_and(|own| own.eq_ignore_ascii_case(extension))
    {
        whole.as_mut_os_string().push(format!(".{extension}"));
    }
    Some(FileLocation::new(whole))
}

fn ask_to_replace(
    ui: &Ui,
    (kit, translator): (&Kit, &Translator),
    file: &FileLocation,
) -> DialogOutcome<()> {
    let title = translator.text(MessageId::new("path-dialog-replace-title"));
    let name = file.name();
    let arguments = Arguments::new().text("file", &name);
    let text = translator.text_with(MessageId::new("path-dialog-replace-text"), &arguments);
    let cancel = translator.text(MessageId::new("dialog-cancel"));
    let replace = translator.text(MessageId::new("path-dialog-replace"));
    Dialog::new("replace-file", &title, &cancel)
        .kind(DialogKind::Confirmation)
        .description(&text)
        .action(ActionKind::Destructive, &replace, ())
        .show(ui, kit, |_| ())
}

#[cfg(test)]
mod tests {
    use spwk_ports_platform::api::FileKind;

    use super::*;

    const FOLDER: &str = if cfg!(windows) {
        r"C:\Layouts"
    } else {
        "/layouts"
    };

    fn question(purpose: FilePurpose) -> FileQuestion {
        FileQuestion {
            purpose,
            title: "Title".to_owned(),
        }
    }

    fn projects() -> FileKind {
        FileKind {
            name: "Projects".to_owned(),
            extensions: vec!["spwk"],
        }
    }

    fn save(name: &str) -> FileQuestion {
        question(FilePurpose::Save {
            kind: projects(),
            suggested_name: name.to_owned(),
        })
    }

    #[test]
    fn a_new_folder_takes_the_place_of_nothing() {
        let purpose = FilePurpose::NewFolder {
            suggested_name: "a/b".to_owned(),
        };
        for (found, expected) in [
            (Ok(Place::Free), Ok(Verdict::Fits)),
            (Ok(Place::File), Err(Trouble::IsTaken)),
            (Ok(Place::Folder), Err(Trouble::IsTaken)),
            (Err(FileError::NotFound), Err(Trouble::NoFolder)),
        ] {
            assert_eq!(judge(found, &purpose), expected);
        }
        let dialog = PathDialog::new(&question(purpose), None);
        assert_eq!(dialog.path, "a-b");
    }

    #[test]
    fn a_name_that_no_platform_refuses_is_suggested() {
        let dialog = PathDialog::new(&save("Harbour: 1/87?"), Some(PathBuf::from(FOLDER)));
        let expected = format!("{FOLDER}{MAIN_SEPARATOR_STR}Harbour- 1-87-.spwk");
        assert_eq!(dialog.path, expected);
        let dialog = PathDialog::new(&question(FilePurpose::Open(projects())), None);
        assert_eq!(dialog.path, "");
    }

    #[test]
    fn a_path_is_whole_and_a_written_file_has_its_extension() {
        let whole = |name: &str| format!("{FOLDER}{MAIN_SEPARATOR_STR}{name}");
        let named = |path: String, question: &FileQuestion| {
            place(&path, question).map(|place| place.as_path().display().to_string())
        };
        let save = save("Plan");
        let expected = Some(whole("Plan.spwk"));
        assert_eq!(named(whole("Plan"), &save), expected);
        assert_eq!(
            named(format!(" \"{}\" ", whole("Plan.spwk")), &save),
            expected
        );
        let any = question(FilePurpose::Save {
            kind: FileKind {
                extensions: Vec::new(),
                ..projects()
            },
            suggested_name: "Plan".to_owned(),
        });
        assert_eq!(named(whole("Plan"), &any), Some(whole("Plan")));
        assert_eq!(named(whole("Plan.v2"), &save), Some(whole("Plan.v2.spwk")));
        assert_eq!(named(whole(""), &save), Some(whole("")));
        let open = question(FilePurpose::Open(projects()));
        assert_eq!(named(whole("Plan"), &open), Some(whole("Plan")));
        for path in ["", "Plan.spwk", "\""] {
            assert_eq!(named(path.to_owned(), &open), None, "{path}");
        }
    }
}
