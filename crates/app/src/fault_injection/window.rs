// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The main window of the program at an operation, on no desktop.

use std::sync::Arc;

use eframe::App;
use eframe::Frame;
use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use eframe::egui::ViewportEvent;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use spwk_l10n::api::Languages;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileQuestion;
use spwk_ports_platform::api::Place;
use spwk_ports_platform::api::PlatformLook;
use spwk_ui::api::Guide;
use spwk_ui::api::GuideState;
use spwk_ui::api::GuideTopic;
use spwk_ui::api::MessageRecord;
use spwk_ui::api::Places;
use spwk_ui::api::PlatformLooks;
use spwk_ui::api::PreferenceStore;
use spwk_ui::api::Preferences;
use spwk_ui::api::ProjectDesk;
use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectRequest;
use spwk_ui::api::ProjectState;
use spwk_ui::api::RecordProblem;
use spwk_ui::api::RecordStore;
use spwk_ui::api::SaveState;
use spwk_ui::api::Setup;

use crate::operation::Operation;
use crate::operation::operation_end::OperationEnd;
use crate::session_end::WindowsEnd;
use crate::system_clock::SystemClock;
use crate::workspaces;

/// What the window does when the user closes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Closing {
    /// It stays and asks whether the layout may be stopped.
    Asked,
    /// It stays and says nothing.
    Held,
    /// It closes.
    Free,
}

/// What the user says to the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Answer {
    Stop,
    Stay,
}

impl Answer {
    const fn label(self) -> &'static str {
        match self {
            Self::Stop => "Stop and quit",
            Self::Stay => "Cancel",
        }
    }
}

/// The main window, which shows the operation that it got.
///
/// The fields are dropped in their order, so that the end of the operation comes after the window.
pub(super) struct Window {
    harness: Harness<'static, Content>,
    _end: OperationEnd<SystemClock>,
}

/// What the window shows.
struct Content(Box<dyn App>);

impl App for Content {
    fn logic(&mut self, context: &Context, frame: &mut Frame) {
        self.0.logic(context, frame);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.0.ui(ui, frame);
    }
}

impl Window {
    /// Gives `operation` to a new window.
    pub(super) fn open(operation: Operation<SystemClock>) -> Self {
        let layout = operation.runtime.layout();
        let setup = Setup {
            languages: Languages::bundled().unwrap(),
            themes: (spwk_theme::api::default_theme().unwrap(), Vec::new()),
            workspaces: (workspaces::FIRST, workspaces::others()),
            preferences: Preferences::default(),
            notices: Vec::new(),
            store: Box::new(Nothing),
            desk: Box::new(EmptyDesk::default()),
            last_stop: Box::new(WindowsEnd::new(operation.trigger.clone(), layout)),
            operation: Box::new(operation.runtime),
            messages: Box::new(operation.messages),
            records: Box::new(Nothing),
            stop: Box::new(operation.stop),
            stop_trigger: Arc::new(operation.trigger),
            supervision: Box::new(operation.windows),
            chooser: Box::new(Nothing),
            places: Box::new(Nothing),
            menu_bar: None,
            guide: Box::new(Nothing),
            looks: Box::new(Nothing),
            has_x11: || false,
        };
        let build = |creation: &mut eframe::CreationContext<'_>| {
            Content(spwk_ui::api::content(setup, &creation.egui_ctx).unwrap())
        };
        let harness = Harness::builder().build_eframe(build);
        Self {
            harness,
            _end: operation.end,
        }
    }

    /// Lets the user close the window.
    pub(super) fn close(&mut self) -> Closing {
        let input = self.harness.input_mut();
        let window = input.viewports.entry(input.viewport_id).or_default();
        window.events.push(ViewportEvent::Close);
        self.harness.step();
        let is_held = self.has_sent(&ViewportCommand::CancelClose);
        // The dialog is there in the next frame at the latest.
        self.harness.step();
        let is_asking = self.harness.query_by_role(Role::AlertDialog).is_some();
        match (is_held, is_asking) {
            (true, true) => Closing::Asked,
            (true, false) => Closing::Held,
            (false, _) => Closing::Free,
        }
    }

    /// Gives `answer` to the open question.
    pub(super) fn answer(&mut self, answer: Answer) {
        self.harness.get_by_label(answer.label()).click_accesskit();
        self.harness.step();
    }

    /// Draws the next frame and says whether the window closes itself in it.
    pub(super) fn wants_to_close(&mut self) -> bool {
        self.harness.step();
        self.has_sent(&ViewportCommand::Close)
    }

    fn has_sent(&self, command: &ViewportCommand) -> bool {
        let mut windows = self.harness.output().viewport_output.values();
        windows.any(|window| window.commands.contains(command))
    }
}

/// An empty Project, which never changes.
#[derive(Debug, Default)]
struct EmptyDesk(ProjectState);

impl ProjectDesk for EmptyDesk {
    fn ask(&mut self, _request: ProjectRequest) {}

    fn state(&mut self) -> &ProjectState {
        &self.0
    }

    fn take_message(&mut self) -> Option<ProjectMessage> {
        None
    }
}

/// Everything that the user does not need for quitting.
#[derive(Debug)]
struct Nothing;

impl PlatformLooks for Nothing {
    fn on_change(&mut self, _notify: Box<dyn Fn() + Send + Sync>) {}

    fn latest(&mut self) -> Option<PlatformLook> {
        None
    }

    fn ask(&mut self) {}
}

impl PreferenceStore for Nothing {
    fn save(&mut self, _preferences: &Preferences) {}

    fn state(&mut self) -> SaveState {
        SaveState::Saved
    }
}

impl RecordStore for Nothing {
    fn save(&mut self, _file: FileLocation, _record: MessageRecord) {}

    fn saved(&mut self) -> Option<Result<(), RecordProblem>> {
        None
    }
}

impl FileChooser for Nothing {
    fn ask(&mut self, _question: FileQuestion) {}

    fn answer(&mut self) -> FileAnswer {
        FileAnswer::Cancelled
    }
}

impl Places for Nothing {
    fn home(&self) -> Option<FileLocation> {
        None
    }

    fn look(&mut self, _place: FileLocation) {}

    fn found(&mut self) -> Option<Result<Place, FileError>> {
        None
    }
}

impl Guide for Nothing {
    fn open(&mut self, _topic: GuideTopic, _language: &str) {}

    fn state(&mut self) -> GuideState {
        GuideState::Opened
    }
}
