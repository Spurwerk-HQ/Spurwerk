// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! New, Open, Save and closing the window, with every question they ask before something is lost.

use std::mem;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::FileKind;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

use crate::export_dialog::ExportDialog;
use crate::project_desk::Changes;
use crate::project_desk::KeptVersion;
use crate::project_desk::ProjectDesk;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectRequest;
use crate::project_desk::ProjectState;
use crate::project_desk::VersionKey;
use crate::project_desk::Work;
use crate::project_text;
use crate::situation::ExportState;
use crate::version_dialog;
use crate::version_dialog::Recovery;
use crate::version_dialog::VersionDialog;

/// The extension of a Project's file.
const EXTENSION: &str = "spwk";

/// How often the window asks whether a file is read, written or chosen.
const POLL: Duration = Duration::from_millis(50);

/// What the user wants to do with files of Projects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FileCommand {
    New,
    Open,
    /// Lists the earlier versions.
    Versions,
    Save,
    SaveAs,
    /// Writes the Project for other programs and people.
    Export,
}

/// What puts the open Project away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    New,
    Open,
    Version(VersionKey),
    Quit,
}

/// What a file is chosen for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Goal {
    Open,
    /// Saving, and then what waits for it.
    Save(Option<Next>),
    /// Writing with the exporter at this place of the list.
    Export(usize),
}

/// How far the user has come. Until the way is done, the window takes no other command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Step {
    #[default]
    Idle,
    /// Waits for what was asked for before, to know whether anything is unsaved.
    Settling(Next),
    /// Asks what happens with unsaved changes.
    Asking(Next),
    Choosing(Goal),
    /// Lets the user choose an earlier version.
    Listing(VersionDialog),
    /// Lets the user choose what is exported.
    Exporting(ExportDialog),
    Opening,
    Saving(Next),
}

/// Something that the user has to read.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Notice {
    Project(ProjectMessage),
    /// Unsaved changes are left from the time before this start.
    LeftUnsaved(KeptVersion),
    /// The platform shows no dialog for files.
    NoChooser,
}

/// What the user answers to unsaved changes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Save,
    Discard,
}

/// The open Project, with what the user is about to do with it.
#[derive(Debug)]
pub(crate) struct ProjectFlow {
    desk: Box<dyn ProjectDesk>,
    chooser: Box<dyn FileChooser>,
    exporters: Vec<ExporterDescriptor>,
    step: Step,
    notice: Option<Notice>,
    /// Whether the window may close without another question.
    is_leaving: bool,
    /// Whether the user has seen what is left from the time before this start.
    is_recovery_offered: bool,
}

impl ProjectFlow {
    pub(crate) const fn new(
        desk: Box<dyn ProjectDesk>,
        chooser: Box<dyn FileChooser>,
        exporters: Vec<ExporterDescriptor>,
    ) -> Self {
        Self {
            desk,
            chooser,
            exporters,
            step: Step::Idle,
            notice: None,
            is_leaving: false,
            is_recovery_offered: false,
        }
    }

    /// The newest state of the Project.
    pub(crate) fn state(&mut self) -> &ProjectState {
        self.desk.state()
    }

    pub(crate) const fn export_state(&self) -> ExportState {
        if self.exporters.is_empty() {
            ExportState::Missing
        } else {
            ExportState::Possible
        }
    }

    /// Asks for something that needs no question.
    pub(crate) fn ask(&mut self, context: &Context, request: ProjectRequest) {
        self.desk.ask(request);
        context.request_repaint();
    }

    /// Whether the window has to wait for the user or a file.
    pub(crate) fn is_modal(&self) -> bool {
        self.step != Step::Idle || self.notice.is_some()
    }

    /// Begins what the user wants to do.
    pub(crate) fn run(&mut self, context: &Context, command: FileCommand, translator: &Translator) {
        match command {
            FileCommand::New => self.step = Step::Settling(Next::New),
            FileCommand::Open => self.step = Step::Settling(Next::Open),
            FileCommand::Versions => self.step = Step::Listing(VersionDialog::default()),
            FileCommand::Export => self.step = Step::Exporting(ExportDialog::default()),
            FileCommand::Save if self.state().file.is_some() => self.desk.ask(ProjectRequest::Save),
            FileCommand::Save | FileCommand::SaveAs => {
                self.step = self.choose(Goal::Save(None), translator);
            }
        }
        context.request_repaint();
    }

    /// Keeps the window open while closing it would lose something, and asks first.
    pub(crate) fn guard_closing(&mut self, context: &Context) {
        let is_closing = context.input(|input| input.viewport().close_requested());
        if !is_closing || self.is_leaving {
            return;
        }
        let state = self.desk.state();
        let is_settled = state.work == Work::Done && state.changes == Changes::None;
        if is_settled && self.step == Step::Idle {
            return;
        }
        context.send_viewport_cmd(ViewportCommand::CancelClose);
        if self.step == Step::Idle {
            self.step = Step::Settling(Next::Quit);
        }
        context.request_repaint();
    }

    /// Goes on as far as possible and shows what the user has to answer or read.
    pub(crate) fn show(&mut self, ui: &Ui, kit: &Kit, translator: &Translator) {
        self.step = self.advance(ui, translator);
        match self.step {
            Step::Asking(next) => self.step = self.unsaved_dialog(ui, kit, translator, next),
            Step::Listing(dialog) => self.step = self.version_dialog(ui, kit, translator, dialog),
            Step::Exporting(dialog) => self.step = self.export_dialog(ui, kit, translator, dialog),
            Step::Idle
            | Step::Settling(_)
            | Step::Choosing(_)
            | Step::Opening
            | Step::Saving(_) => {}
        }
        if self.notice.is_none() {
            self.notice = self.next_notice();
        }
        if let Some(notice) = self.notice.take() {
            self.notice = self.notice_dialog(ui, kit, translator, notice);
        }
        let is_waiting = !matches!(
            self.step,
            Step::Idle | Step::Asking(_) | Step::Listing(_) | Step::Exporting(_)
        );
        let state = self.desk.state();
        if is_waiting || [state.work, state.checks].contains(&Work::Busy) {
            ui.request_repaint_after(POLL);
        }
    }

    fn next_notice(&mut self) -> Option<Notice> {
        if let Some(message) = self.desk.take_message() {
            return Some(Notice::Project(message));
        }
        if self.is_recovery_offered {
            return None;
        }
        let version = self.desk.state().left_unsaved.clone()?;
        self.is_recovery_offered = true;
        Some(Notice::LeftUnsaved(version))
    }

    fn advance(&mut self, context: &Context, translator: &Translator) -> Step {
        let state = self.desk.state();
        let (is_busy, is_unsaved) = (state.work == Work::Busy, state.changes == Changes::Unsaved);
        match mem::take(&mut self.step) {
            Step::Settling(next) if !is_busy && is_unsaved => Step::Asking(next),
            Step::Settling(next) if !is_busy => self.go_on(context, next, translator),
            Step::Saving(_) if !is_busy && is_unsaved => Step::Idle,
            Step::Saving(next) if !is_busy => self.go_on(context, next, translator),
            Step::Opening if !is_busy => Step::Idle,
            Step::Choosing(goal) => self.follow_chooser(goal, translator),
            step @ (Step::Idle
            | Step::Settling(_)
            | Step::Asking(_)
            | Step::Listing(_)
            | Step::Exporting(_)
            | Step::Opening
            | Step::Saving(_)) => step,
        }
    }

    /// Puts the open Project away, whose changes are saved or not wanted.
    fn go_on(&mut self, context: &Context, next: Next, translator: &Translator) -> Step {
        match next {
            Next::New => self.desk.ask(ProjectRequest::New),
            Next::Open => return self.choose(Goal::Open, translator),
            Next::Version(version) => {
                self.desk.ask(ProjectRequest::OpenVersion(version));
                return Step::Opening;
            }
            Next::Quit => {
                // Tells an end that the user wanted from a crash.
                self.desk.ask(ProjectRequest::New);
                self.is_leaving = true;
                context.send_viewport_cmd(ViewportCommand::Close);
            }
        }
        context.request_repaint();
        Step::Idle
    }

    fn choose(&mut self, goal: Goal, translator: &Translator) -> Step {
        let state = self.desk.state();
        let project_kind = (MessageId::new("project-file-kind"), EXTENSION);
        let (title, (kind, extension)) = match goal {
            Goal::Open => (MessageId::new("project-open-title"), project_kind),
            Goal::Save(_) => (MessageId::new("project-save-title"), project_kind),
            Goal::Export(place) => {
                let Some(exporter) = self.exporters.get(place) else {
                    return Step::Idle;
                };
                let kind = (exporter.file.name, exporter.file.extension);
                (MessageId::new("export-title"), kind)
            }
        };
        let purpose = match goal {
            Goal::Open => FilePurpose::Open,
            Goal::Save(_) | Goal::Export(_) => FilePurpose::Save {
                suggested_name: project_text::name(state, translator),
            },
        };
        self.chooser.ask(FileQuestion {
            purpose,
            title: translator.text(title).into_owned(),
            kind: FileKind {
                name: translator.text(kind).into_owned(),
                extension,
            },
        });
        Step::Choosing(goal)
    }

    fn follow_chooser(&mut self, goal: Goal, translator: &Translator) -> Step {
        let file = match self.chooser.answer() {
            FileAnswer::Waiting => return Step::Choosing(goal),
            FileAnswer::Cancelled => return Step::Idle,
            FileAnswer::Failed => {
                self.notice = Some(Notice::NoChooser);
                return Step::Idle;
            }
            FileAnswer::Chosen(file) => file,
        };
        match goal {
            Goal::Open => {
                self.desk.ask(ProjectRequest::Open(file));
                Step::Opening
            }
            Goal::Save(next) => {
                self.desk.ask(ProjectRequest::SaveAs(file));
                next.map_or(Step::Idle, Step::Saving)
            }
            Goal::Export(place) => {
                if let Some(exporter) = self.exporters.get(place) {
                    self.desk.ask(ProjectRequest::Export {
                        exporter: exporter.component.id,
                        file,
                        language: translator.tag().to_owned(),
                    });
                }
                Step::Idle
            }
        }
    }

    fn export_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: ExportDialog,
    ) -> Step {
        match dialog.show(ui, kit, translator, &self.exporters) {
            DialogOutcome::Open => Step::Exporting(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(place) => {
                ui.request_repaint();
                self.choose(Goal::Export(place), translator)
            }
        }
    }

    /// Asks what happens with the changes that `next` would lose.
    fn unsaved_dialog(&mut self, ui: &Ui, kit: &Kit, translator: &Translator, next: Next) -> Step {
        let title = translator.text(MessageId::new("project-unsaved-title"));
        let description = project_text::unsaved(self.desk.state(), translator);
        let save = translator.text(MessageId::new("project-unsaved-save"));
        let discard = translator.text(MessageId::new("project-unsaved-discard"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let outcome = Dialog::new("unsaved-project", &title, &cancel)
            .kind(DialogKind::Confirmation)
            .description(&description)
            .action(ActionKind::Default, &save, Answer::Save)
            .action(ActionKind::Destructive, &discard, Answer::Discard)
            .show(ui, kit, |_| ());
        match outcome {
            DialogOutcome::Open => Step::Asking(next),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(Answer::Discard) => self.go_on(ui, next, translator),
            DialogOutcome::Chosen(Answer::Save) => {
                if self.desk.state().file.is_some() {
                    self.desk.ask(ProjectRequest::Save);
                    Step::Saving(next)
                } else {
                    self.choose(Goal::Save(Some(next)), translator)
                }
            }
        }
    }

    fn version_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: VersionDialog,
    ) -> Step {
        let versions = &self.desk.state().versions;
        match dialog.show(ui, kit, translator, versions) {
            DialogOutcome::Open => Step::Listing(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(version) => {
                ui.request_repaint();
                Step::Settling(Next::Version(version))
            }
        }
    }

    /// Offers changes that the program kept before it ended; returns whether the offer still stands.
    fn recovery_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        version: &KeptVersion,
    ) -> bool {
        match version_dialog::offer(ui, kit, translator, version) {
            DialogOutcome::Open => return true,
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(Recovery::Open) => {
                self.step = Step::Settling(Next::Version(version.key));
            }
            DialogOutcome::Chosen(Recovery::GiveUp) => {
                self.desk.ask(ProjectRequest::GiveUp(version.key));
            }
        }
        ui.request_repaint();
        false
    }

    /// Tells the user what happened; returns the notice as long as its dialog is open.
    fn notice_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        notice: Notice,
    ) -> Option<Notice> {
        let text = match &notice {
            Notice::Project(message) => {
                project_text::message(message, self.desk.state(), translator)
            }
            Notice::NoChooser => project_text::no_chooser(translator),
            Notice::LeftUnsaved(version) => {
                return self
                    .recovery_dialog(ui, kit, translator, version)
                    .then_some(notice);
            }
        };
        let close = translator.text(MessageId::new("dialog-close"));
        let copy = translator.text(MessageId::new("project-save-copy"));
        let mut dialog = Dialog::new("project-notice", &text.title, &close);
        let is_copy_offered = matches!(&notice, Notice::Project(ProjectMessage::OpenedReadOnly))
            && self.desk.state().access.allows_copy();
        if is_copy_offered {
            dialog = dialog.action(ActionKind::Default, &copy, ());
        }
        let outcome = dialog.show(ui, kit, |ui| {
            for (index, paragraph) in text.paragraphs.iter().enumerate() {
                Paragraph::new(index, paragraph).show(ui, kit);
            }
        });
        match outcome {
            DialogOutcome::Open => Some(notice),
            DialogOutcome::Cancelled => None,
            DialogOutcome::Chosen(()) => {
                self.step = self.choose(Goal::Save(None), translator);
                None
            }
        }
    }
}
