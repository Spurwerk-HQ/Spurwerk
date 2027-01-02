// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Adding, updating and removing themes and languages, step by step (R-UI-15, R-L10N-6).

use std::mem;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileKind;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

use crate::file_request::FileRequest;
use crate::pack_desk::InstalledPack;
use crate::pack_desk::LanguageFont;
use crate::pack_desk::LoadedPacks;
use crate::pack_desk::PackAnswer;
use crate::pack_desk::PackDesk;
use crate::pack_desk::PackKind;
use crate::pack_desk::PackRequest;
use crate::pack_dialog;
use crate::pack_dialog::PackChoice;
use crate::pack_dialog::PackDialog;
use crate::pack_report::PackReport;

/// How often the window asks whether the disk is done.
const POLL: Duration = Duration::from_millis(50);

/// The extension of a pack in one file, and that of the manifest of one in a folder.
const PACK_FILES: [&str; 2] = ["zip", "toml"];

/// What a place is chosen for.
#[derive(Clone, Copy, Debug)]
enum Goal {
    Install,
    Template(PackKind),
}

/// How far the user has come.
#[derive(Debug, Default)]
enum Step {
    #[default]
    Idle,
    Listing(PackDialog),
    Choosing(Goal),
    /// Waits for the disk. The text tells the user what is done then.
    Working(Option<String>),
    Reporting(PackReport),
    Removing(InstalledPack),
    /// Says why nothing was done.
    Failed(String),
}

/// What has to be put into effect.
#[derive(Debug)]
pub(crate) struct PackNews {
    /// What the user reads about it.
    pub(crate) text: Option<String>,
    /// What can be chosen now, if that changed.
    pub(crate) loaded: Option<LoadedPacks>,
}

/// What the workbench has to do for the dialogs.
#[derive(Debug)]
pub(crate) enum PackOrder {
    /// Puts this into effect.
    Follow(Box<PackNews>),
    /// Opens the gallery in place of the list.
    OpenGallery,
}

/// The dialogs about packs.
#[derive(Debug)]
pub(crate) struct PackFlow {
    desk: Box<dyn PackDesk>,
    step: Step,
    /// Whether the desk still reads the fonts of the languages after the start of the program.
    awaits_fonts: bool,
}

impl PackFlow {
    /// Begins with a desk that already reads the packs, `languages` among them.
    pub(crate) fn new(desk: Box<dyn PackDesk>, languages: &Languages) -> Self {
        Self {
            desk,
            step: Step::Idle,
            awaits_fonts: languages.iter().any(|one| one.font().is_some()),
        }
    }

    /// The fonts of the languages, once, as soon as they are read after the start.
    pub(crate) fn take_first_fonts(&mut self, context: &Context) -> Option<Vec<LanguageFont>> {
        if !self.awaits_fonts || self.has_dialog() {
            return None;
        }
        let Some(answer) = self.desk.take_answer() else {
            context.request_repaint_after(POLL);
            return None;
        };
        self.awaits_fonts = false;
        match answer {
            PackAnswer::Loaded(loaded) => Some(loaded.fonts),
            PackAnswer::Checked(_) | PackAnswer::TemplateWritten(_) | PackAnswer::Failed(_) => None,
        }
    }

    pub(crate) const fn has_dialog(&self) -> bool {
        !matches!(self.step, Step::Idle)
    }

    /// Reads the packs and lists them.
    pub(crate) fn open(&mut self, context: &Context) {
        self.awaits_fonts = false;
        self.step = self.ask(PackRequest::Reload);
        context.request_repaint();
    }

    /// Lists the packs as they were read last.
    pub(crate) fn list(&mut self) {
        self.step = listing();
    }

    /// Shows what the user has to answer or read; returns what the workbench has to do.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        files: &mut FileRequest,
    ) -> Option<PackOrder> {
        let mut order = None;
        self.step = match mem::take(&mut self.step) {
            Step::Idle => return None,
            Step::Listing(mut dialog) => {
                match dialog.show(ui, kit, translator, self.desk.installed()) {
                    DialogOutcome::Open => return self.stay(Step::Listing(dialog)),
                    DialogOutcome::Cancelled => Step::Idle,
                    DialogOutcome::Chosen(PackChoice::Gallery) => {
                        order = Some(PackOrder::OpenGallery);
                        Step::Idle
                    }
                    DialogOutcome::Chosen(choice) => self.choose(choice, translator, files),
                }
            }
            Step::Choosing(goal) => match files.show(ui, kit, translator) {
                FileAnswer::Waiting => {
                    ui.request_repaint_after(POLL);
                    return self.stay(Step::Choosing(goal));
                }
                FileAnswer::Cancelled | FileAnswer::Failed => listing(),
                FileAnswer::Chosen(place) => self.ask(match goal {
                    Goal::Install => PackRequest::Check(place),
                    Goal::Template(kind) => PackRequest::WriteTemplate(kind, place),
                }),
            },
            Step::Working(done) => {
                let Some(answer) = self.desk.take_answer() else {
                    ui.request_repaint_after(POLL);
                    return self.stay(Step::Working(done));
                };
                let (step, change) = follow(answer, done, translator);
                order = change.map(|news| PackOrder::Follow(Box::new(news)));
                step
            }
            Step::Reporting(mut report) => match report.show(ui, kit, translator) {
                DialogOutcome::Open => return self.stay(Step::Reporting(report)),
                DialogOutcome::Cancelled => listing(),
                DialogOutcome::Chosen(()) => {
                    self.desk.ask(PackRequest::Install);
                    let done = translator.text(MessageId::new("pack-installed"));
                    Step::Working(Some(done.into_owned()))
                }
            },
            Step::Removing(pack) => {
                match pack_dialog::confirm_removal(ui, kit, translator, &pack) {
                    DialogOutcome::Open => return self.stay(Step::Removing(pack)),
                    DialogOutcome::Cancelled => listing(),
                    DialogOutcome::Chosen(()) => {
                        self.desk.ask(PackRequest::Remove(pack.kind, pack.id));
                        let done = translator.text(MessageId::new("pack-removed"));
                        Step::Working(Some(done.into_owned()))
                    }
                }
            }
            Step::Failed(cause) => match show_failure(ui, kit, translator, &cause) {
                DialogOutcome::Open => return self.stay(Step::Failed(cause)),
                DialogOutcome::Cancelled | DialogOutcome::Chosen(()) => listing(),
            },
        };
        ui.request_repaint();
        order
    }

    fn stay(&mut self, step: Step) -> Option<PackOrder> {
        self.step = step;
        None
    }

    fn ask(&mut self, request: PackRequest) -> Step {
        self.desk.ask(request);
        Step::Working(None)
    }

    fn choose(
        &mut self,
        choice: PackChoice,
        translator: &Translator,
        files: &mut FileRequest,
    ) -> Step {
        let text = |id| translator.text(id).into_owned();
        let (goal, title, purpose) = match choice {
            PackChoice::Gallery => return Step::Idle,
            PackChoice::Remove(pack) => return Step::Removing(pack),
            PackChoice::Reload => {
                self.desk.ask(PackRequest::Reload);
                return Step::Working(Some(text(MessageId::new("packs-reloaded"))));
            }
            PackChoice::Install => {
                let kind = FileKind {
                    name: text(MessageId::new("pack-file-kind")),
                    extensions: PACK_FILES.to_vec(),
                };
                let title = MessageId::new("pack-choose-title");
                (Goal::Install, title, FilePurpose::Open(kind))
            }
            PackChoice::Template(kind) => {
                let (title, name) = match kind {
                    PackKind::Theme => (
                        MessageId::new("theme-template-title"),
                        MessageId::new("theme-template-name"),
                    ),
                    PackKind::Language => (
                        MessageId::new("language-template-title"),
                        MessageId::new("language-template-name"),
                    ),
                };
                let suggested_name = text(name);
                let purpose = FilePurpose::NewFolder { suggested_name };
                (Goal::Template(kind), title, purpose)
            }
        };
        let title = text(title);
        files.ask(FileQuestion { purpose, title }, None);
        Step::Choosing(goal)
    }
}

fn listing() -> Step {
    Step::Listing(PackDialog::default())
}

fn follow(
    answer: PackAnswer,
    done: Option<String>,
    translator: &Translator,
) -> (Step, Option<PackNews>) {
    match answer {
        PackAnswer::Checked(checked) => (Step::Reporting(PackReport::new(checked)), None),
        PackAnswer::Loaded(loaded) => {
            let news = PackNews {
                text: done,
                loaded: Some(*loaded),
            };
            (listing(), Some(news))
        }
        PackAnswer::TemplateWritten(folder) => {
            let arguments = Arguments::new().text("folder", &folder);
            let text = translator.text_with(MessageId::new("template-written"), &arguments);
            let news = PackNews {
                text: Some(text),
                loaded: None,
            };
            (listing(), Some(news))
        }
        PackAnswer::Failed(cause) => (Step::Failed(cause), None),
    }
}

fn show_failure(ui: &Ui, kit: &Kit, translator: &Translator, cause: &str) -> DialogOutcome<()> {
    let title = translator.text(MessageId::new("pack-failed-title"));
    let close = translator.text(MessageId::new("dialog-close"));
    let arguments = Arguments::new().text("cause", cause);
    let text = translator.text_with(MessageId::new("pack-failed"), &arguments);
    Dialog::new("pack-failure", &title, &close).show(ui, kit, |ui| {
        Paragraph::new("text", &text).show(ui, kit);
    })
}
