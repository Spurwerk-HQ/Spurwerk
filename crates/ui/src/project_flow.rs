// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! New, Open, Save and closing the window, with every question they ask before something is lost.

mod attachments;
mod chooser;
mod dialogs;
mod imports;

use std::collections::BTreeSet;
use std::mem;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ImportedSet;
use spwk_document::api::Date;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_project::api::CommandError;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_kit::api::Kit;

use self::attachments::AttachmentCopy;
use crate::attachment_dialog::AttachmentDialog;
use crate::attachment_form::AttachmentForm;
use crate::catalogue_text;
use crate::data_set_dialog::DataSetDialog;
use crate::export_dialog::Export;
use crate::export_dialog::ExportDialog;
use crate::exporters::Exporters;
use crate::file_request::FileRequest;
use crate::import_dialog::ImportDialog;
use crate::project_desk::Changes;
use crate::project_desk::KeptVersion;
use crate::project_desk::ProjectDesk;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;
use crate::project_desk::ProjectRequest;
use crate::project_desk::ProjectState;
use crate::project_desk::VersionKey;
use crate::project_desk::Work;
use crate::project_text;
use crate::refusal_text;
use crate::situation::ExportState;
use crate::version_dialog::VersionDialog;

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
    /// Lists what was imported into the Catalogue.
    DataSets,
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
#[derive(Clone, Debug)]
enum Goal {
    Open,
    /// Saving, and then what waits for it.
    Save(Option<Next>),
    Export(Export),
    Import(CatalogueImporterDescriptor),
    /// Adding a file to this note.
    Attach(ObjectId),
    /// Writing a file of a note.
    ExportAttachment(AttachmentCopy),
}

/// How far the user has come. Until the way is done, the window takes no other command.
#[derive(Debug, Default)]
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
    /// Shows what was imported.
    ShowingDataSets(DataSetDialog),
    /// Asks whether a data set is to go.
    Removing(Arc<ImportedSet>),
    /// Shows what an import would bring.
    Importing(ImportDialog),
    /// Shows the files of a note.
    ShowingAttachments(AttachmentDialog),
    /// Asks what a file of a note is.
    Describing(AttachmentForm),
    /// Waits for a file that is read for this note.
    Attaching(ObjectId),
    Opening,
    Saving(Next),
}

/// How articles keep a command from being carried out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArticleObstacle {
    /// The Catalogue knows no mirrored counterpart.
    NoCounterpart,
    /// The Project uses them in another version than the copied pieces.
    OtherVersion,
    /// The Catalogue no longer holds them, so their pieces cannot be copied.
    NotCopied,
}

/// Something that the user has to read.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Notice {
    Project(ProjectNotice),
    /// Unsaved changes are left from the time before this start.
    LeftUnsaved(KeptVersion),
    /// These articles keep a command from being carried out.
    Articles(ArticleObstacle, BTreeSet<ArticleId>),
}

/// Work that went well in the background.
#[derive(Debug)]
enum Done {
    /// The export into the file with this name.
    Export(String),
    Import(Arc<ImportedSet>),
    /// An edit that the Project did not take.
    Refused(CommandError),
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
    files: FileRequest,
    exporters: Exporters,
    importers: Vec<CatalogueImporterDescriptor>,
    today: fn() -> Option<Date>,
    step: Step,
    notice: Option<Notice>,
    /// What is done in the background, until the user is told.
    done: Vec<Done>,
    /// Whether the window may close without another question.
    is_leaving: bool,
    /// Whether the user has seen what is left from the time before this start.
    is_recovery_offered: bool,
}

impl ProjectFlow {
    pub(crate) fn new(
        desk: Box<dyn ProjectDesk>,
        files: FileRequest,
        (exporters, importers): (Exporters, Vec<CatalogueImporterDescriptor>),
        today: fn() -> Option<Date>,
    ) -> Self {
        Self {
            desk,
            files,
            exporters,
            importers,
            today,
            step: Step::Idle,
            notice: None,
            done: Vec::new(),
            is_leaving: false,
            is_recovery_offered: false,
        }
    }

    /// The newest state of the Project.
    pub(crate) fn state(&mut self) -> &ProjectState {
        self.desk.state()
    }

    pub(crate) fn export_state(&self) -> ExportState {
        if self.exporters.contents().is_empty() {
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

    /// Tells the user how `articles` kept a command from being carried out.
    pub(crate) fn tell_obstacle(
        &mut self,
        context: &Context,
        obstacle: ArticleObstacle,
        articles: BTreeSet<ArticleId>,
    ) {
        self.notice = Some(Notice::Articles(obstacle, articles));
        context.request_repaint();
    }

    /// Whether the window has to wait for the user or a file.
    pub(crate) fn is_modal(&self) -> bool {
        !self.is_idle() || self.notice.is_some()
    }

    const fn is_idle(&self) -> bool {
        matches!(self.step, Step::Idle)
    }

    /// Begins what the user wants to do.
    pub(crate) fn run(&mut self, context: &Context, command: FileCommand, translator: &Translator) {
        match command {
            FileCommand::New => self.step = Step::Settling(Next::New),
            FileCommand::Open => self.step = Step::Settling(Next::Open),
            FileCommand::Versions => self.step = Step::Listing(VersionDialog::default()),
            FileCommand::Export => {
                self.step = Step::Exporting(ExportDialog::new(&self.exporters));
            }
            FileCommand::DataSets => {
                self.step = Step::ShowingDataSets(DataSetDialog::default());
            }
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
        if is_settled && self.is_idle() {
            return;
        }
        context.send_viewport_cmd(ViewportCommand::CancelClose);
        if self.is_idle() {
            self.step = Step::Settling(Next::Quit);
        }
        context.request_repaint();
    }

    /// Goes on as far as possible and shows what the user has to answer or read.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        lengths: LengthUnit,
    ) {
        if self.notice.is_none() {
            self.notice = self.next_notice();
        }
        self.step = match self.advance(ui, translator) {
            Step::Asking(next) => self.unsaved_dialog(ui, kit, translator, next),
            Step::Choosing(goal) => self.follow_choice(ui, kit, translator, goal),
            Step::Listing(dialog) => self.version_dialog(ui, kit, translator, dialog),
            Step::Exporting(dialog) => self.export_dialog(ui, kit, (translator, lengths), dialog),
            Step::ShowingDataSets(dialog) => self.data_set_dialog(ui, kit, translator, dialog),
            Step::Removing(set) => self.removal_dialog(ui, kit, translator, set),
            Step::Importing(dialog) => self.import_dialog(ui, kit, translator, dialog),
            Step::ShowingAttachments(dialog) => self.attachment_dialog(ui, kit, translator, dialog),
            Step::Describing(form) => self.attachment_form(ui, kit, translator, form),
            step @ (Step::Idle
            | Step::Settling(_)
            | Step::Attaching(_)
            | Step::Opening
            | Step::Saving(_)) => step,
        };
        if let Some(notice) = self.notice.take() {
            self.notice = self.notice_dialog(ui, kit, translator, notice);
        }
        let is_waiting = matches!(
            self.step,
            Step::Settling(_)
                | Step::Choosing(_)
                | Step::Attaching(_)
                | Step::Opening
                | Step::Saving(_)
        );
        let state = self.desk.state();
        if is_waiting || [state.work, state.checks].contains(&Work::Busy) {
            ui.request_repaint_after(POLL);
        }
    }

    /// Says what is done in the background since the last call.
    pub(crate) fn take_done(&mut self, translator: &Translator) -> Vec<String> {
        let done = mem::take(&mut self.done).into_iter();
        done.map(|done| match done {
            Done::Export(file) => project_text::exported(&file, translator),
            Done::Import(set) => catalogue_text::imported(&set, translator),
            Done::Refused(reason) => refusal_text::refused(reason, translator),
        })
        .collect()
    }

    fn next_notice(&mut self) -> Option<Notice> {
        while let Some(message) = self.desk.take_message() {
            match message {
                ProjectMessage::Exported(file) => self.done.push(Done::Export(file)),
                ProjectMessage::Imported(set) => self.done.push(Done::Import(set)),
                ProjectMessage::Attached(note) => self.describe_last(note),
                ProjectMessage::Refused(reason) => self.done.push(Done::Refused(reason)),
                ProjectMessage::Preview(preview) => {
                    self.step = Step::Importing(ImportDialog::new(preview));
                }
                ProjectMessage::Notice(notice) => return Some(Notice::Project(notice)),
            }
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
            Step::Attaching(note) if !is_busy && self.notice.is_none() => {
                Step::ShowingAttachments(AttachmentDialog::new(note))
            }
            step @ (Step::Idle
            | Step::Settling(_)
            | Step::Asking(_)
            | Step::Choosing(_)
            | Step::Listing(_)
            | Step::Exporting(_)
            | Step::ShowingDataSets(_)
            | Step::Removing(_)
            | Step::Importing(_)
            | Step::ShowingAttachments(_)
            | Step::Describing(_)
            | Step::Attaching(_)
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
}
