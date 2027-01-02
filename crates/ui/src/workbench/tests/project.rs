// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! New, Open, Save, Undo and closing the window.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;

use spwk_catalogue::api::CatalogueCommand;
use spwk_document::api::Edition;
use spwk_geometry::api::GeometryError;
use spwk_layout_import::api::Suggestions;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_ports_platform::api::Place;
use spwk_project::api::Command as Edit;
use spwk_project::api::CommandError;
use spwk_project::api::EditKind;
use spwk_project::api::EditSummary;
use spwk_project::api::Editor;
use spwk_track::api::Refusal;

use super::*;
use crate::browser::GuideTopic;
use crate::list_desk::ListRequest;
use crate::path_dialog::Places;
use crate::project_desk::Changes;
use crate::project_desk::ExportJob;
use crate::project_desk::MissingPart;
use crate::project_desk::MissingReason;
use crate::project_desk::OpenFailure;
use crate::project_desk::OpenedProject;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectDesk;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;
use crate::project_desk::ProjectPart;
use crate::project_desk::ProjectRequest;
use crate::project_desk::SaveProblem;
use crate::project_desk::Work;
use crate::refusal_text;

/// The folder of the user.
pub(super) const HOME: &str = if cfg!(windows) { r"C:\Home" } else { "/home" };

/// A desk and a chooser that note what they are asked and answer what the test tells them.
#[derive(Clone, Debug)]
pub(super) struct Files(Rc<RefCell<Content>>);

#[derive(Debug)]
pub(super) struct Content {
    pub(super) state: ProjectState,
    pub(super) messages: VecDeque<ProjectMessage>,
    requests: Vec<String>,
    pub(super) edition: Option<Edition>,
    pub(super) questions: Vec<FileQuestion>,
    pub(super) answer: FileAnswer,
    /// What there is at every place on the disk.
    pub(super) found: Option<Result<Place, FileError>>,
    /// The paths that were looked at.
    pub(super) looked_at: Vec<PathBuf>,
    /// Carries edits out, if the test wants that.
    pub(super) editor: Option<Editor>,
}

#[derive(Debug)]
struct FakeDesk {
    files: Files,
    /// What the window borrows.
    shown: ProjectState,
}

impl Files {
    pub(super) fn new(state: ProjectState) -> Self {
        Self(Rc::new(RefCell::new(Content {
            state,
            messages: VecDeque::new(),
            requests: Vec::new(),
            edition: None,
            questions: Vec::new(),
            answer: FileAnswer::Waiting,
            found: None,
            looked_at: Vec::new(),
            editor: None,
        })))
    }

    pub(super) fn desk(&self) -> Box<dyn ProjectDesk> {
        Box::new(FakeDesk {
            files: self.clone(),
            shown: ProjectState::default(),
        })
    }

    pub(super) fn chooser(&self) -> Box<dyn FileChooser> {
        Box::new(self.clone())
    }

    pub(super) fn places(&self) -> Box<dyn Places> {
        Box::new(self.clone())
    }

    pub(super) fn change(&self, change: impl FnOnce(&mut Content)) {
        change(&mut self.0.borrow_mut());
    }

    pub(super) fn requests(&self) -> Vec<String> {
        self.0.borrow().requests.clone()
    }
}

impl Content {
    /// Shows one of the open Projects.
    fn show(&mut self, opening: u64) {
        let open = self.state.open.iter();
        let shown = open.clone().find(|one| one.opening == opening).unwrap();
        self.state.opening = shown.opening;
        self.state.file = shown.file.clone();
        self.state.changes = shown.changes;
    }

    /// Puts the shown Project away and shows the last of the others, or an empty one.
    fn close(&mut self) {
        let closed = self.state.opening;
        let others = self.state.open.iter().filter(|one| one.opening != closed);
        self.state.open = others.cloned().collect();
        if let Some(last) = self.state.open.last().map(|last| last.opening) {
            self.show(last);
        } else {
            self.state.file = None;
            self.state.changes = Changes::None;
        }
    }

    pub(super) fn execute(&mut self, edit: Edit) {
        if let Some(editor) = &mut self.editor {
            editor.execute(edit).unwrap();
            self.state.project = Arc::new(editor.project().clone());
        }
    }
}

impl ProjectDesk for FakeDesk {
    fn ask(&mut self, request: ProjectRequest) {
        let text = match request {
            ProjectRequest::Open(file) => format!("open {}", file.name()),
            ProjectRequest::SaveAs(file) => format!("save as {}", file.name()),
            ProjectRequest::Export(
                file,
                ExportJob::Project {
                    exporter, language, ..
                },
            ) => {
                let exporter = exporter.as_str();
                format!("{exporter} into {} in {language}", file.name())
            }
            ProjectRequest::Export(
                file,
                ExportJob::Document {
                    exporter,
                    document,
                    data,
                    ..
                },
            ) => {
                self.files
                    .change(|content| content.edition = Some(document.edition));
                let (exporter, title) = (exporter.as_str(), &document.title);
                let mut text = format!("{exporter} into {} with the title '{title}'", file.name());
                if let Some(short) = &document.sheet_title {
                    text = format!("{text} on sheet '{short}'");
                }
                if exporter == "png" {
                    let [width, _] = document.density.size(document.page);
                    text = format!("{text}, {width} pixels wide");
                }
                match data {
                    Some(data) => format!("{text} and the data of {}", data.as_str()),
                    None => text,
                }
            }
            ProjectRequest::Export(file, ExportJob::Attachment(attachment)) => {
                format!("{} into {}", attachment.media_type().name(), file.name())
            }
            ProjectRequest::Attach(note, file) => format!("attach {} to {note:?}", file.name()),
            ProjectRequest::ReadImage(image) => {
                format!("read an image of type {}", image.media_type().name())
            }
            ProjectRequest::New => "New".to_owned(),
            ProjectRequest::Show(opening) => {
                self.files.change(|content| content.show(opening));
                format!("show {opening}")
            }
            ProjectRequest::Close => {
                self.files.change(Content::close);
                "Close".to_owned()
            }
            ProjectRequest::CloseAll => "Close all".to_owned(),
            ProjectRequest::Save => "Save".to_owned(),
            ProjectRequest::Edit(edit) => {
                let text = format!("Edit {edit:?}");
                self.files.change(|content| content.execute(edit));
                text
            }
            ProjectRequest::Undo => "Undo".to_owned(),
            ProjectRequest::Redo => "Redo".to_owned(),
            ProjectRequest::Autosave(autosave) => format!("{autosave:?}"),
            ProjectRequest::OpenVersion(key) => format!("open version {}", key.number),
            ProjectRequest::GiveUp(key) => format!("give up version {}", key.number),
            ProjectRequest::PreviewImport(file) => format!("read articles in {}", file.name()),
            ProjectRequest::Languages(languages) => {
                format!("{} languages", languages.iter().count())
            }
            ProjectRequest::ReadLayout(file) => format!("read layout {}", file.name()),
            ProjectRequest::ReadVehicles(file) => format!("read vehicles in {}", file.name()),
            ProjectRequest::OpenLayout(layout, Suggestions::Unconfirmed) => {
                format!("open layout {}", layout.name)
            }
            ProjectRequest::OpenLayout(layout, Suggestions::Confirmed) => {
                format!("open layout {} with suggestions", layout.name)
            }
            ProjectRequest::ChangeCatalogue(CatalogueCommand::Import(set)) => {
                format!("import {}", set.source().collection)
            }
            ProjectRequest::ChangeCatalogue(CatalogueCommand::RemoveImport(id)) => {
                format!("remove {id}")
            }
            ProjectRequest::UndoCatalogue => "undo in the Catalogue".to_owned(),
            ProjectRequest::RedoCatalogue => "redo in the Catalogue".to_owned(),
            ProjectRequest::ReadList(ListRequest {
                purpose,
                file,
                separator,
                ..
            }) => format!("read {purpose:?} in {} with {separator:?}", file.name()),
            ProjectRequest::ChangePrices(command) => prices::change(&command),
            ProjectRequest::UndoPrices => "undo in the prices".to_owned(),
            ProjectRequest::RedoPrices => "redo in the prices".to_owned(),
            ProjectRequest::Collection(request) => collection::request(&request),
        };
        self.files.change(|content| content.requests.push(text));
    }

    fn state(&mut self) -> &ProjectState {
        self.shown = self.files.0.borrow().state.clone();
        &self.shown
    }

    fn take_message(&mut self) -> Option<ProjectMessage> {
        self.files.0.borrow_mut().messages.pop_front()
    }
}

impl FileChooser for Files {
    fn ask(&mut self, question: FileQuestion) {
        self.change(|content| content.questions.push(question));
    }

    fn answer(&mut self) -> FileAnswer {
        self.0.borrow().answer.clone()
    }
}

impl Places for Files {
    fn home(&self) -> Option<FileLocation> {
        Some(FileLocation::new(PathBuf::from(HOME)))
    }

    fn look(&mut self, place: FileLocation) {
        self.change(|content| content.looked_at.push(place.as_path().to_owned()));
    }

    fn found(&mut self) -> Option<Result<Place, FileError>> {
        self.0.borrow().found
    }
}

fn file(name: &str) -> FileLocation {
    FileLocation::new(PathBuf::from("/layouts").join(name))
}

fn unsaved(name: Option<&str>) -> ProjectState {
    ProjectState {
        file: name.map(file),
        changes: Changes::Unsaved,
        ..ProjectState::default()
    }
}

fn open(project: ProjectState) -> Window {
    Start {
        project,
        ..Start::default()
    }
    .open()
}

impl Window {
    fn title(&self) -> Option<String> {
        self.harness.root().accesskit_node().label()
    }

    pub(super) fn click(&mut self, label: &str) {
        let buttons = [Role::Button, Role::DefaultButton].into_iter();
        let mut buttons =
            buttons.filter_map(|role| self.harness.query_by_role_and_label(role, label));
        buttons.next().unwrap().click();
        drop(buttons);
        self.harness.run();
    }

    pub(super) fn is_asking(&self) -> bool {
        self.harness.query_by_role(Role::AlertDialog).is_some()
    }

    /// Closes the window as the desktop does; returns what the window answers.
    pub(super) fn close(&mut self) -> Vec<ViewportCommand> {
        let input = self.harness.input_mut();
        let viewport = input.viewports.entry(input.viewport_id).or_default();
        viewport.events.push(eframe::egui::ViewportEvent::Close);
        self.harness.step();
        let commands = self.commands();
        let input = self.harness.input_mut();
        let viewport = input.viewports.entry(input.viewport_id).or_default();
        viewport.events.clear();
        self.harness.run();
        commands
    }

    fn commands(&self) -> Vec<ViewportCommand> {
        let output = self.harness.output();
        let viewports = output.viewport_output.values();
        viewports.flat_map(|one| one.commands.clone()).collect()
    }
}

#[test]
fn the_title_names_the_project_and_its_state() {
    let read_only = ProjectState {
        file: Some(file("Harbour.spwk")),
        access: ProjectAccess::ReadOnly(Vec::new()),
        ..ProjectState::default()
    };
    for (platform, project, title) in [
        (
            Platform::Windows,
            unsaved(None),
            "Untitled (changed) – Spurwerk",
        ),
        (
            Platform::Linux,
            unsaved(Some("Harbour.spwk")),
            "Harbour (changed)",
        ),
        (Platform::MacOs, read_only, "Harbour (read-only)"),
    ] {
        let window = Start {
            platform,
            project,
            ..Start::default()
        }
        .open();
        assert_eq!(window.title().as_deref(), Some(title));
    }
}

#[test]
fn shortcuts_reach_the_project() {
    let edit = EditSummary {
        kind: EditKind::Move,
        pieces: 3,
    };
    let project = ProjectState {
        file: Some(file("Harbour.spwk")),
        undo: Some(edit),
        redo: Some(edit),
        ..ProjectState::default()
    };
    let mut window = open(project);
    let shift = Modifiers::COMMAND | Modifiers::SHIFT;
    window.press(Modifiers::COMMAND, Key::S);
    window.press(Modifiers::COMMAND, Key::Z);
    window.press(Modifiers::COMMAND, Key::Y);
    window.press(shift, Key::Z);
    window.press(Modifiers::COMMAND, Key::N);
    let expected = ["Save", "Undo", "Redo", "Redo", "New"];
    assert_eq!(window.files.requests(), expected);
}

#[test]
fn the_menu_names_what_it_undoes() {
    let edit = EditSummary {
        kind: EditKind::Move,
        pieces: 3,
    };
    let mut window = open(ProjectState {
        undo: Some(edit),
        ..ProjectState::default()
    });
    window.press(Modifiers::NONE, Key::F10);
    window.press(Modifiers::NONE, Key::ArrowRight);
    window.press(Modifiers::NONE, Key::ArrowDown);
    let item = |label| {
        let item = window.harness.get_by_role_and_label(Role::MenuItem, label);
        item.accesskit_node().is_disabled()
    };
    assert!(!item("Undo move of 3 objects"));
    assert!(item("Redo"));
}

#[test]
fn nothing_is_undone_without_an_edit() {
    let mut window = open(ProjectState::default());
    window.press(Modifiers::COMMAND, Key::Z);
    assert_eq!(window.files.requests(), [""; 0]);
}

#[test]
fn unsaved_changes_are_lost_only_on_request() {
    let mut window = open(unsaved(Some("Harbour.spwk")));
    window.press(Modifiers::COMMAND, Key::W);
    assert!(window.is_asking());
    window
        .harness
        .get_by_value("Harbour has changes that are not saved.");
    window.press(Modifiers::NONE, Key::F1);
    let page = window.opened.borrow().first().cloned();
    assert_eq!(page, Some(help::guide(GuideTopic::Project, "en-GB")));
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.is_asking());
    assert_eq!(window.files.requests(), [""; 0]);

    window.press(Modifiers::COMMAND, Key::W);
    window.click("Discard changes");
    assert_eq!(window.files.requests(), ["Close"]);
}

#[test]
fn saving_goes_first_and_the_wish_follows() {
    let mut window = open(unsaved(Some("Harbour.spwk")));
    window.press(Modifiers::COMMAND, Key::W);
    window
        .files
        .change(|content| content.state.work = Work::Busy);
    window.click("Save");
    window.harness.run_steps(3);
    assert_eq!(window.files.requests(), ["Save"]);
    window.files.change(|content| {
        content.state.work = Work::Done;
        content.state.changes = Changes::None;
    });
    window.harness.run_steps(3);
    assert_eq!(window.files.requests(), ["Save", "Close"]);
}

#[test]
fn a_failed_save_keeps_the_project_open() {
    let mut window = open(unsaved(Some("Harbour.spwk")));
    window.press(Modifiers::COMMAND, Key::W);
    window.files.change(|content| {
        let problem = SaveProblem::NoSpace;
        let message = ProjectNotice::NotSaved("Harbour.spwk".to_owned(), problem).into();
        content.messages.push_back(message);
    });
    window.click("Save");
    assert!(!window.is_asking());
    let dialog = window.text("project-not-saved-title");
    window.harness.get_by_role_and_label(Role::Dialog, &dialog);
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), ["Save"]);
}

#[test]
fn lost_files_are_told_with_what_to_do() {
    let mut window = open(unsaved(Some("Harbour.spwk")));
    window.files.change(|content| {
        let message = ProjectNotice::FilesLost.into();
        content.messages.push_back(message);
    });
    window.harness.run_steps(3);
    let dialog = window.text("files-lost-title");
    window.harness.get_by_role_and_label(Role::Dialog, &dialog);
    let what_to_do = window.text("files-lost-restart");
    window.harness.get_by_label(&what_to_do);
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
}

#[test]
fn an_untitled_project_is_saved_where_the_user_says() {
    let mut window = open(unsaved(None));
    window.files.change(|content| {
        content.answer = FileAnswer::Chosen(file("Harbour.spwk"));
    });
    window.press(Modifiers::COMMAND, Key::S);
    assert_eq!(window.files.requests(), ["save as Harbour.spwk"]);

    let questions = window.files.0.borrow().questions.clone();
    assert_eq!(questions.len(), 1);
    let FilePurpose::Save {
        kind,
        suggested_name,
    } = &questions[0].purpose
    else {
        panic!("{questions:?}");
    };
    assert_eq!(suggested_name, "Untitled");
    assert_eq!(kind.extensions, ["spwk"]);
}

#[test]
fn opening_asks_for_the_file_and_takes_no_for_an_answer() {
    let mut window = open(ProjectState::default());
    window
        .files
        .change(|content| content.answer = FileAnswer::Cancelled);
    window.press(Modifiers::COMMAND, Key::O);
    assert_eq!(window.files.requests(), [""; 0]);
    window.files.change(|content| {
        content.answer = FileAnswer::Chosen(file("Harbour.spwk"));
    });
    window.press(Modifiers::COMMAND, Key::O);
    assert_eq!(window.files.requests(), ["open Harbour.spwk"]);
}

#[test]
fn the_window_closes_only_when_nothing_is_lost() {
    let mut window = open(ProjectState::default());
    assert!(!window.close().contains(&ViewportCommand::CancelClose));

    let mut window = open(unsaved(None));
    assert!(window.close().contains(&ViewportCommand::CancelClose));
    assert!(window.is_asking());
    let discard = window.text("project-unsaved-discard");
    window
        .harness
        .get_by_role_and_label(Role::Button, &discard)
        .click();
    window.harness.step();
    window.harness.step();
    assert!(!window.close().contains(&ViewportCommand::CancelClose));
}

#[test]
fn a_damaged_project_is_offered_as_a_copy() {
    for (reason, is_offered) in [
        (MissingReason::Damaged, true),
        (MissingReason::Newer, false),
        (MissingReason::NotMigrated, true),
    ] {
        let mut window = open(ProjectState {
            file: Some(file("Harbour.spwk")),
            access: ProjectAccess::ReadOnly(vec![MissingPart {
                part: ProjectPart::Track,
                reason,
            }]),
            ..ProjectState::default()
        });
        window.files.change(|content| {
            content
                .messages
                .push_back(ProjectNotice::OpenedReadOnly.into());
        });
        window.harness.run();
        assert!(window.has_dialog());
        let copy = window.text("project-save-copy");
        let role = Role::DefaultButton;
        let button = window.harness.query_by_role_and_label(role, &copy);
        assert_eq!(button.is_some(), is_offered);
        window.press(Modifiers::NONE, Key::Escape);
        window.press(Modifiers::COMMAND, Key::S);
        assert_eq!(window.files.requests(), [""; 0]);
        assert_eq!(window.files.0.borrow().questions.len(), 0);
    }
}

#[test]
fn every_message_names_the_file_in_both_languages() {
    let failures = [
        OpenFailure::Missing,
        OpenFailure::Denied,
        OpenFailure::TooLarge,
        OpenFailure::NoProject,
        OpenFailure::Broken,
        OpenFailure::OtherPreRelease("0.3.0-alpha.1".to_owned()),
        OpenFailure::Newer,
        OpenFailure::Unreadable,
    ];
    let problems = [
        SaveProblem::NoFolder,
        SaveProblem::Denied,
        SaveProblem::NoSpace,
        SaveProblem::TooLarge,
        SaveProblem::OwnFile,
        SaveProblem::OtherProject,
        SaveProblem::NotWritten,
    ];
    let name = || "Harbour.spwk".to_owned();
    let failures = failures.map(|failure| ProjectNotice::NotOpened(name(), failure));
    let problems = problems.map(|problem| ProjectNotice::NotSaved(name(), problem));
    let messages: Vec<_> = failures.into_iter().chain(problems).collect();
    let languages = Languages::bundled().unwrap();
    let mut texts = std::collections::BTreeSet::new();
    for tag in LANGUAGES {
        let translator = Translator::new(&languages, tag).unwrap();
        for message in &messages {
            let state = ProjectState::default();
            let text = project_text::notice(message, &state, &translator);
            assert!(text.paragraphs[0].contains("Harbour.spwk"), "{text:?}");
            texts.insert(text.paragraphs[0].clone());
        }
    }
    assert_eq!(texts.len(), messages.len() * LANGUAGES.len());
}

#[test]
fn a_refused_edit_says_why_in_every_language() {
    let curve = Refusal::Curve(GeometryError::NoLength);
    let reasons = [
        Refusal::UnknownPiece,
        Refusal::UnknownLayer,
        Refusal::UnknownEndpoint,
        Refusal::UnknownShape,
        Refusal::Locked,
        Refusal::Connected,
        Refusal::Apart,
        Refusal::FixedShape,
        Refusal::NoCounterpart,
        Refusal::LayerInUse,
        Refusal::OutOfRange,
        Refusal::Full,
        curve,
    ];
    let reasons = reasons.map(CommandError::Track);
    let others = [
        CommandError::OtherVersion,
        CommandError::TooManyFiles,
        CommandError::UnknownFile,
    ];
    let reasons = reasons.into_iter().chain(others);
    let bundled = Languages::bundled().unwrap();
    for tag in LANGUAGES {
        let translator = Translator::new(&bundled, tag).unwrap();
        for reason in reasons.clone() {
            let text = refusal_text::refused(reason, &translator);
            assert!(text.ends_with('.') && !text.contains('{'), "{text}");
        }
    }
    let mut window = Start::default().open();
    let locked = CommandError::Track(Refusal::Locked);
    window.files.change(|content| {
        let message = ProjectMessage::Refused(locked);
        content.messages.push_back(message);
    });
    window.harness.run_steps(3);
    assert!(!window.has_dialog());
    window.harness.get_by_value(
        "Nothing was changed: something in the selection or its layer is locked. Unlock it first.",
    );
}

/// A window with two open Projects, of which the second one is shown.
fn two_projects(changes: [Changes; 2]) -> Window {
    let open = |(opening, name): (u64, &str), changes| OpenedProject {
        opening,
        file: Some(file(name)),
        name: None,
        changes,
    };
    let [first, second] = changes;
    let projects = [
        open((1, "Harbour.spwk"), first),
        open((2, "Depot.spwk"), second),
    ];
    let mut state = ProjectState {
        open: projects.into(),
        ..ProjectState::default()
    };
    state.opening = 2;
    state.file = Some(file("Depot.spwk"));
    state.changes = second;
    self::open(state)
}

#[test]
fn the_list_of_open_projects_leads_to_another_one() {
    let mut window = open(ProjectState::default());
    assert!(!window.is_item_enabled("File", "Open Projects…"));
    let mut window = two_projects([Changes::Unsaved, Changes::None]);
    window.press(Modifiers::COMMAND | Modifiers::SHIFT, Key::O);
    let rows = window.harness.get_all_by_role(Role::Row);
    let names: Vec<_> = rows
        .filter_map(|row| row.accesskit_node().label())
        .collect();
    assert_eq!(names, ["Harbour, Not saved", "Depot, "]);
    window.press(Modifiers::NONE, Key::ArrowUp);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.files.requests(), ["show 1"]);
    assert!(!window.has_dialog());
    assert_eq!(
        window.title().as_deref(),
        Some("Harbour (changed) – Spurwerk")
    );
}

#[test]
fn quitting_asks_about_every_project_with_unsaved_changes() {
    let mut window = two_projects([Changes::Unsaved, Changes::None]);
    window.close();
    window
        .harness
        .get_by_value("Harbour has changes that are not saved.");
    window.press(Modifiers::NONE, Key::Escape);
    assert_eq!(window.files.requests(), ["show 1"]);

    let mut window = two_projects([Changes::Unsaved, Changes::Unsaved]);
    window.close();
    window
        .harness
        .get_by_value("Depot has changes that are not saved.");
    window.click("Discard changes");
    window
        .harness
        .get_by_value("Harbour has changes that are not saved.");
    assert_eq!(window.files.requests(), ["Close"]);
    let button = Role::Button;
    let discard = window
        .harness
        .get_by_role_and_label(button, "Discard changes");
    discard.click();
    window.harness.step();
    window.harness.step();
    window.harness.step();
    assert_eq!(window.files.requests(), ["Close", "Close", "Close all"]);
}

#[test]
fn a_new_project_takes_nothing_away() {
    let mut window = open(unsaved(Some("Harbour.spwk")));
    window.press(Modifiers::COMMAND, Key::N);
    assert!(!window.is_asking());
    assert_eq!(window.files.requests(), ["New"]);
}
