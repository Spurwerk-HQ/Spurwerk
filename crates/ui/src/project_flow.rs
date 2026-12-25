// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! New, Open, Save and closing the window, with every question they ask before something is lost.

mod attachments;
mod chooser;
mod dialogs;
mod help;
mod imports;
mod messages;
mod parts;
mod prices;

use std::collections::BTreeSet;
use std::mem;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_catalogue::api::ArticleId;
use spwk_document::api::Date;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_ports_interchange::api::LayoutImporterDescriptor;
use spwk_ports_interchange::api::ListImporterDescriptor;
use spwk_project::api::ListedParts;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_kit::api::Kit;

use self::attachments::AttachmentCopy;
use self::messages::Done;
use crate::api::Ending;
use crate::attachment_dialog::AttachmentDialog;
use crate::attachment_form::AttachmentForm;
use crate::data_set_dialog::DataSetDialog;
use crate::export_dialog::Export;
use crate::export_dialog::ExportDialog;
use crate::exporters::Exporters;
use crate::file_request::FileRequest;
use crate::import_dialog::ImportDialog;
use crate::layout_dialog::LayoutDialog;
use crate::parts_import_dialog::PartsImportDialog;
use crate::price_dialog::PriceDialog;
use crate::price_form::PriceForm;
use crate::price_import_dialog::PriceImportDialog;
use crate::project_desk::Changes;
use crate::project_desk::KeptVersion;
use crate::project_desk::ProjectDesk;
use crate::project_desk::ProjectNotice;
use crate::project_desk::ProjectRequest;
use crate::project_desk::ProjectState;
use crate::project_desk::Work;
use crate::project_list_dialog::ProjectListDialog;
use crate::situation::Abilities;
use crate::situation::Ability;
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
    /// Opens a layout of another program.
    ImportLayout,
    /// Lists what was imported into the Catalogue.
    DataSets,
    /// Opens the parts of a list beside those of the plan.
    ImportParts,
    /// Lists the prices of the user.
    Prices,
    /// Lists the open Projects.
    Projects,
    /// Puts the shown Project away.
    Close,
    /// Ends the program to delete its data.
    RemoveData,
}

/// What puts Projects away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    /// Closes the shown one.
    Close,
    /// Closes all of them with the window, for what comes after it.
    Quit(Ending),
}

/// What a file is chosen for.
#[derive(Clone, Debug)]
enum Goal {
    Open,
    /// Saving, and then what waits for it.
    Save(Option<Next>),
    Export(Export),
    Import(CatalogueImporterDescriptor),
    ImportLayout,
    /// Reading a price list.
    ImportPrices(ListImporterDescriptor),
    /// Reading a list of parts.
    ImportParts(ListImporterDescriptor),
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
    /// Lets the user choose which open Project is shown.
    Switching(ProjectListDialog),
    /// Lets the user choose what is exported.
    Exporting(Box<ExportDialog>),
    /// Shows what was imported.
    ShowingDataSets(DataSetDialog),
    /// Shows what an import would bring.
    Importing(ImportDialog),
    /// Shows what a layout of another program holds.
    PreviewingLayout(LayoutDialog),
    /// Shows the prices of the user.
    ListingPrices(PriceDialog),
    /// Asks for the price of an article, from the list of the prices or without it.
    Pricing(PriceForm, Option<PriceDialog>),
    /// Shows what a price list would change.
    ImportingPrices(Box<PriceImportDialog>),
    /// Shows what a list of parts holds.
    ImportingParts(Box<PartsImportDialog>),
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

/// What the user answers to unsaved changes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Save,
    Discard,
}

/// What this build holds to read and write files of other programs.
#[derive(Debug)]
pub(crate) struct Components {
    pub(crate) exporters: Exporters,
    pub(crate) importers: Vec<CatalogueImporterDescriptor>,
    pub(crate) layout_importers: Vec<LayoutImporterDescriptor>,
    pub(crate) list_importers: Vec<ListImporterDescriptor>,
}

/// The open Project, with what the user is about to do with it.
#[derive(Debug)]
pub(crate) struct ProjectFlow {
    desk: Box<dyn ProjectDesk>,
    files: FileRequest,
    components: Components,
    today: fn() -> Option<Date>,
    step: Step,
    notice: Option<Notice>,
    /// The list that the user has opened from a file, for every Project.
    listed: Option<Arc<ListedParts>>,
    /// Whether that list is still to be shown.
    is_list_new: bool,
    /// What is done in the background, until the user is told.
    done: Vec<Done>,
    /// Whether the window may close without another question.
    is_leaving: bool,
    ending: Ending,
    /// Whether the user has seen what is left from the time before this start.
    is_recovery_offered: bool,
}

impl ProjectFlow {
    pub(crate) fn new(
        desk: Box<dyn ProjectDesk>,
        files: FileRequest,
        components: Components,
        today: fn() -> Option<Date>,
    ) -> Self {
        Self {
            desk,
            files,
            components,
            today,
            step: Step::Idle,
            notice: None,
            listed: None,
            is_list_new: false,
            done: Vec::new(),
            is_leaving: false,
            ending: Ending::Closed,
            is_recovery_offered: false,
        }
    }

    /// Asks the user for files, one at a time.
    pub(crate) const fn files(&mut self) -> &mut FileRequest {
        &mut self.files
    }

    /// The newest state of the Project.
    pub(crate) fn state(&mut self) -> &ProjectState {
        self.desk.state()
    }

    /// Whether the user can export something and import layouts.
    pub(crate) fn abilities(&self) -> Abilities {
        let Components {
            exporters,
            layout_importers,
            list_importers,
            ..
        } = &self.components;
        Abilities {
            export: Ability::given(!exporters.contents(None).is_empty()),
            layout_import: Ability::given(!layout_importers.is_empty()),
            list_import: Ability::given(!list_importers.is_empty()),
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

    /// What the user wants once the window is closed.
    pub(crate) const fn ending(&self) -> Ending {
        self.ending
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
            FileCommand::New => {
                self.desk.ask(ProjectRequest::New);
                self.step = Step::Opening;
            }
            FileCommand::Open => self.step = self.choose(Goal::Open, translator),
            FileCommand::Close => self.step = Step::Settling(Next::Close),
            FileCommand::RemoveData => {
                self.step = Step::Settling(Next::Quit(Ending::RemoveData));
            }
            FileCommand::Projects => {
                self.step = Step::Switching(ProjectListDialog::default());
            }
            FileCommand::Versions => self.step = Step::Listing(VersionDialog::default()),
            FileCommand::Export => {
                let dialog = ExportDialog::new(&self.components.exporters);
                self.step = Step::Exporting(Box::new(dialog));
            }
            FileCommand::ImportLayout => {
                self.step = self.choose(Goal::ImportLayout, translator);
            }
            FileCommand::ImportParts => self.step = self.choose_parts(translator),
            FileCommand::DataSets => {
                self.step = Step::ShowingDataSets(DataSetDialog::default());
            }
            FileCommand::Prices => self.step = Step::ListingPrices(PriceDialog::default()),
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
        let is_saved = state.changes == Changes::None && state.other_unsaved().is_none();
        let is_settled = state.work == Work::Done && is_saved;
        if is_settled && self.is_idle() {
            return;
        }
        context.send_viewport_cmd(ViewportCommand::CancelClose);
        if self.is_idle() {
            self.step = Step::Settling(Next::Quit(Ending::Closed));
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
        languages: &Languages,
    ) {
        if self.notice.is_none() {
            self.notice = self.next_notice();
        }
        self.step = match self.advance(ui) {
            Step::Asking(next) => self.unsaved_dialog(ui, kit, translator, next),
            Step::Choosing(goal) => self.follow_choice(ui, kit, translator, goal),
            Step::Listing(dialog) => self.version_dialog(ui, kit, translator, dialog),
            Step::Switching(dialog) => self.project_list(ui, kit, translator, dialog),
            Step::Exporting(dialog) => {
                self.export_dialog(ui, kit, (translator, lengths, languages), dialog)
            }
            Step::ShowingDataSets(dialog) => self.data_set_dialog(ui, kit, translator, dialog),
            Step::Importing(dialog) => self.import_dialog(ui, kit, translator, dialog),
            Step::PreviewingLayout(dialog) => {
                self.layout_dialog(ui, kit, (translator, lengths), dialog)
            }
            Step::ListingPrices(dialog) => self.price_dialog(ui, kit, translator, dialog),
            Step::Pricing(form, list) => self.price_form(ui, kit, translator, (form, list)),
            Step::ImportingPrices(dialog) => self.price_import_dialog(ui, kit, translator, dialog),
            Step::ImportingParts(dialog) => self.parts_import_dialog(ui, kit, translator, dialog),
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

    fn advance(&mut self, context: &Context) -> Step {
        let state = self.desk.state();
        let (is_busy, is_unsaved) = (state.work == Work::Busy, state.changes == Changes::Unsaved);
        match mem::take(&mut self.step) {
            Step::Settling(next) if !is_busy && is_unsaved => Step::Asking(next),
            Step::Settling(next) if !is_busy => self.go_on(context, next),
            Step::Saving(_) if !is_busy && is_unsaved => Step::Idle,
            Step::Saving(next) if !is_busy => self.go_on(context, next),
            Step::Opening if !is_busy => Step::Idle,
            Step::Attaching(note) if !is_busy && self.notice.is_none() => {
                Step::ShowingAttachments(AttachmentDialog::new(note))
            }
            step @ (Step::Idle
            | Step::Settling(_)
            | Step::Asking(_)
            | Step::Choosing(_)
            | Step::Listing(_)
            | Step::Switching(_)
            | Step::Exporting(_)
            | Step::ShowingDataSets(_)
            | Step::Importing(_)
            | Step::PreviewingLayout(_)
            | Step::ListingPrices(_)
            | Step::Pricing(..)
            | Step::ImportingPrices(_)
            | Step::ImportingParts(_)
            | Step::ShowingAttachments(_)
            | Step::Describing(_)
            | Step::Attaching(_)
            | Step::Opening
            | Step::Saving(_)) => step,
        }
    }

    /// Does what puts Projects away, once the changes of the shown one are saved.
    fn go_on(&mut self, context: &Context, next: Next) -> Step {
        context.request_repaint();
        match next {
            Next::Close => {
                self.desk.ask(ProjectRequest::Close);
                Step::Opening
            }
            Next::Quit(ending) => {
                if let Some(other) = self.desk.state().other_unsaved() {
                    self.desk.ask(ProjectRequest::Show(other));
                    return Step::Settling(next);
                }
                // Tells an end that the user wanted from a crash.
                self.desk.ask(ProjectRequest::CloseAll);
                self.is_leaving = true;
                self.ending = ending;
                context.send_viewport_cmd(ViewportCommand::Close);
                Step::Idle
            }
        }
    }

    /// Puts the shown Project away without its changes.
    fn discard(&mut self, context: &Context, next: Next) -> Step {
        context.request_repaint();
        self.desk.ask(ProjectRequest::Close);
        match next {
            Next::Close => Step::Opening,
            Next::Quit(_) => Step::Settling(next),
        }
    }
}
