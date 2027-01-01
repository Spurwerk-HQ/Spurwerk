// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The main window of the program at an operation, on no desktop.

use std::cell::OnceCell;
use std::rc::Rc;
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
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::Stop;
use spwk_emergency_stop::api::StopNumber;
use spwk_l10n::api::Languages;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileQuestion;
use spwk_ports_platform::api::Place;
use spwk_ports_platform::api::PlatformLook;
use spwk_runtime::api::Request;
use spwk_runtime::api::Snapshot;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;
use spwk_theme::api::InstalledTheme;
use spwk_ui::api::Guide;
use spwk_ui::api::GuideState;
use spwk_ui::api::GuideTopic;
use spwk_ui::api::MessageRecord;
use spwk_ui::api::OperationBusy;
use spwk_ui::api::OperationDesk;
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
use spwk_ui::api::StopDesk;

use crate::fault_injection::Failure;
use crate::fault_injection::fault;
use crate::fault_injection::hang::Hang;
use crate::operation::Operation;
use crate::operation::operation_end::OperationEnd;
use crate::runtime_thread::RuntimeThread;
use crate::session_end::WindowsEnd;
use crate::stop_path::StopPath;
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

/// The resources loaded before the operation starts its watchdogs.
pub(super) struct Resources {
    languages: Languages,
    theme: InstalledTheme,
}

/// The main window and the first stop that reached its view of the latch.
pub(super) struct Window {
    harness: Harness<'static, Content>,
    first: Rc<OnceCell<Stop>>,
    pending: Rc<Pause>,
}

/// The window owns the runtime handle after the first frame.
#[derive(Debug, Default)]
struct Pause {
    requested: OnceCell<Hang>,
    outcome: OnceCell<Result<(), Failure>>,
}

#[derive(Debug)]
struct WindowRuntime {
    runtime: RuntimeThread,
    pending: Rc<Pause>,
}

impl OperationDesk for WindowRuntime {
    fn snapshot(&mut self) -> &Snapshot {
        if self.pending.outcome.get().is_none()
            && let Some(hang) = self.pending.requested.get()
        {
            let paused = fault::hang_up(hang, &mut self.runtime);
            if paused.is_ok() {
                fault::ask_to_start(&mut self.runtime);
            }
            self.pending
                .outcome
                .set(paused)
                .expect("one pause per window");
        }
        self.runtime.snapshot()
    }

    fn may_run_on(&self) -> bool {
        self.runtime.may_run_on()
    }

    fn ask(&mut self, request: Request) -> Result<(), OperationBusy> {
        self.runtime.ask(request)
    }
}

#[derive(Debug)]
struct ObservedDesk {
    path: StopPath,
    first: Rc<OnceCell<Stop>>,
}

impl StopDesk for ObservedDesk {
    fn state(&mut self) -> &LatchState {
        let state = self.path.state();
        if let Some(stop) = state.stop {
            self.first.get_or_init(|| stop);
        }
        state
    }

    fn release(&mut self, number: StopNumber) {
        self.path.release(number);
    }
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

impl Resources {
    pub(super) fn load() -> Self {
        Self {
            languages: Languages::bundled().expect("bundled languages"),
            theme: spwk_theme::api::default_theme().expect("default theme"),
        }
    }

    /// Keep the end alive until the window has gone and the runtime can return.
    pub(super) fn attach(
        self,
        operation: Operation<SystemClock>,
    ) -> (OperationEnd<SystemClock>, impl FnOnce() -> Window) {
        let layout = operation.runtime.layout();
        let first = Rc::new(OnceCell::new());
        let pending = Rc::new(Pause::default());
        let setup = Setup {
            languages: self.languages,
            themes: (self.theme, Vec::new()),
            workspaces: (workspaces::FIRST, workspaces::others()),
            preferences: Preferences::default(),
            notices: Vec::new(),
            store: Box::new(Nothing),
            desk: Box::new(EmptyDesk::default()),
            last_stop: Box::new(WindowsEnd::new(operation.trigger.clone(), layout)),
            operation: Box::new(WindowRuntime {
                runtime: operation.runtime,
                pending: Rc::clone(&pending),
            }),
            messages: Box::new(operation.messages),
            records: Box::new(Nothing),
            stop: Box::new(ObservedDesk {
                path: operation.stop,
                first: Rc::clone(&first),
            }),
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
        let open = move || Window {
            harness: Harness::builder().build_eframe(build),
            first,
            pending,
        };
        (operation.end, open)
    }
}

impl Window {
    /// Hangs the runtime in a backend call before any close event reaches the window.
    pub(super) fn pause(&mut self, hang: &Hang) -> Result<(), Failure> {
        self.pending
            .requested
            .set(hang.clone())
            .expect("one pause per window");
        self.harness.step();
        self.pending
            .outcome
            .get()
            .copied()
            .ok_or(Failure::NoFault)?
    }

    pub(super) fn first_stop(&self) -> Option<Stop> {
        self.first.get().copied()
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

    /// Gives `answer` to the open question and says when it reached the window.
    pub(super) fn answer(&mut self, answer: Answer, clock: &impl Clock) -> Timestamp {
        // Finding the button takes the test longer than the program takes to stop the layout.
        self.harness.get_by_label(answer.label()).click_accesskit();
        let given_at = clock.now();
        self.harness.step();
        given_at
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
