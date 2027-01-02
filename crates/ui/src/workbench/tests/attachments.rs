// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files that belong to a note.

use glam::DVec2;
use spwk_attachment::api::Attachment;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::sample_photo;
use spwk_track::api::Alternative;
use spwk_track::api::DrawingShape;
use spwk_track::api::NoteFile;
use spwk_ui_canvas::api::Figure;

use super::*;
use crate::attachment_desk::AttachFailure;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;

fn photo() -> Attachment {
    Attachment::new(&sample_photo("Mira Beispiel"), "png").unwrap()
}

fn manual() -> Attachment {
    Attachment::new(b"How to wire a signal", "txt").unwrap()
}

/// A window with a note that is selected.
fn with_note() -> Window {
    drawing::with("Note", Some("Signal"))
}

/// A window that asks what the photo is that a note has just got.
fn with_photo(language: &str, size: Vec2) -> Window {
    let mut window = Start {
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open();
    window.files.change(|content| {
        content.editor = Some(Editor::new(Project::default()));
        let shape = Figure::Note.shape(DVec2::ZERO, DVec2::ZERO);
        let layer = ObjectId::FIRST;
        content.execute(Edit::Annotate { shape, layer });
    });
    window.receive(photo());
    window
}

impl Window {
    /// Adds a file to the only note, as the desk does once it is read.
    fn receive(&mut self, attachment: Attachment) {
        self.files.change(|content| {
            let drawing = content.state.project.track().drawings().next();
            let note = drawing.unwrap().id;
            content.execute(Edit::Attach { note, attachment });
            content.messages.push_back(ProjectMessage::Attached(note));
        });
        self.harness.run();
    }

    /// Types a title in the open dialog.
    fn name_file(&mut self, title: &str) {
        self.tab_to("Title");
        let field = self.harness.get_by_role_and_label(Role::TextInput, "Title");
        field.type_text(title);
        self.harness.run();
        self.press(Modifiers::NONE, Key::Tab);
    }

    pub(super) fn dialog_fits(&self, case: &str) {
        let dialog = self.harness.get_by_role(Role::Dialog).rect();
        assert_fits_in(self, dialog, case);
    }

    fn note_files(&mut self) -> Vec<NoteFile> {
        let shapes = self.shapes();
        shapes
            .iter()
            .flat_map(DrawingShape::files)
            .cloned()
            .collect()
    }

    fn answer_file(&mut self, path: &str) {
        let file = FileLocation::new(path.into());
        self.files
            .change(|content| content.answer = FileAnswer::Chosen(file));
    }
}

#[test]
fn the_keyboard_alone_attaches_and_describes_a_photo() {
    let mut window = with_note();
    window.open_drawing("command-attachments");
    assert!(window.shows("No file belongs to this note yet"));
    window.answer_file("/photos/IMG_0815.png");
    window.enter_on("attachments-attach");
    window.files.change(|content| {
        let question = content.questions.last().unwrap();
        assert!(matches!(&question.purpose, FilePurpose::Open(kind) if kind.extensions.is_empty()));
    });
    window.harness.run();
    let asked = window.files.requests().pop().unwrap();
    assert!(asked.starts_with("attach IMG_0815.png"), "{asked}");

    window.receive(photo());
    assert!(window.shows("The copy holds no metadata"));
    window.name_file("The old station");
    let label = window.text("attachment-description");
    window.write(&label, "A station of red brick");
    window.confirm("Apply");
    let [file] = window.note_files().try_into().unwrap();
    assert_eq!(file.title, "The old station");
    let shown = Alternative::Text("A station of red brick".to_owned());
    assert_eq!(file.alternative, shown);
    for text in ["The old station", "PNG image", "A station of red brick"] {
        assert!(window.shows(text), "{text}");
    }
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
}

#[test]
fn an_image_can_be_decoration() {
    let mut window = with_note();
    window.receive(photo());
    let label = window.text("attachment-decorative");
    window.tab_to(&label);
    window.press(Modifiers::NONE, Key::Space);
    let description = window.text("attachment-description");
    assert!(!window.shows(&description));
    window.confirm("Apply");
    assert_eq!(window.note_files()[0].alternative, Alternative::Decorative);
    assert!(window.shows("Decorative"));
}

#[test]
fn the_metadata_of_other_files_are_told() {
    let mut window = with_note();
    window.receive(manual());
    assert!(window.shows("The file keeps its own metadata"));
    let decorative = window.text("attachment-decorative");
    assert!(!window.shows(&decorative));
}

#[test]
fn a_file_is_exported_with_its_title_and_removed() {
    let mut window = with_note();
    window.receive(manual());
    window.name_file("Wiring");
    window.confirm("Apply");
    window.answer_file("/out/Wiring.txt");
    window.enter_on("attachments-export");
    window.files.change(|content| {
        let question = content.questions.last().unwrap();
        let is_text = matches!(&question.purpose, FilePurpose::Save { kind, suggested_name }
            if kind.extensions == ["txt"] && suggested_name == "Wiring");
        assert!(is_text, "{question:?}");
    });
    window.harness.run();
    let asked = window.files.requests().pop().unwrap();
    assert_eq!(asked, "text/plain into Wiring.txt");
    window.enter_on("attachments-remove");
    assert_eq!(window.note_files(), []);
    assert!(window.shows("No file belongs to this note yet"));
}

#[test]
fn a_project_that_can_only_be_read_still_gives_its_files() {
    let mut window = with_note();
    let command = window.text("command-attachments");
    window
        .files
        .change(|content| content.state.access = ProjectAccess::ReadOnly(Vec::new()));
    window.harness.run();
    assert!(!window.is_item_enabled("Drawing", &command));
    window.receive(manual());
    window.press(Modifiers::NONE, Key::Escape);
    window.press(Modifiers::NONE, Key::Escape);
    window.open_drawing("command-attachments");
    let buttons = |window: &Window, id| {
        let label = window.text(id);
        let found = window.harness.query_all_by_label(&label);
        found.count()
    };
    assert_eq!(buttons(&window, "attachments-export"), 1);
    for id in [
        "attachments-attach",
        "attachments-describe",
        "attachments-remove",
    ] {
        assert_eq!(buttons(&window, id), 0, "{id}");
    }
}

#[test]
fn the_dialogs_fit_the_smallest_window_in_every_language() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let mut window = with_photo(language, smallest(scale.factor()));
            window.dialog_fits(language);
            window.press(Modifiers::NONE, Key::Escape);
            window.dialog_fits(language);
        }
    }
}

#[test]
fn every_problem_is_told_in_both_languages() {
    for language in LANGUAGES {
        for failure in [
            AttachFailure::Missing,
            AttachFailure::Denied,
            AttachFailure::TooLarge,
            AttachFailure::Empty,
            AttachFailure::Image,
            AttachFailure::TooManyPixels,
            AttachFailure::Unreadable,
        ] {
            let mut window = Start {
                preferences: in_language(language),
                size: smallest(2.0),
                ..Start::default()
            }
            .open();
            window.tell(ProjectNotice::NotAttached("x.png".to_owned(), failure));
            assert!(window.shows("x.png"), "{failure:?}");
        }
    }
}

#[cfg(windows)]
#[test]
fn the_list_looks_as_designed() {
    let mut window = with_note();
    window.receive(photo());
    window.name_file("The old station");
    draw_alone(|| window.harness.snapshot("attachment-photo"));
    window.confirm("Apply");
    window.receive(manual());
    window.press(Modifiers::NONE, Key::Escape);
    draw_alone(|| window.harness.snapshot("attachments"));
}
