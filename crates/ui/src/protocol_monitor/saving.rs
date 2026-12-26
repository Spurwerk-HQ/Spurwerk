// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Saving the record of the protocol monitor into a file that the user chooses.

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileKind;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::project_flow::ProjectFlow;
use crate::protocol_monitor::recorded::Recorded;
use crate::protocol_monitor::recorded::whole;
use crate::record_store::RecordProblem;
use crate::record_store::RecordStore;

/// The ending of the files, without its dot.
const EXTENSION: &str = "csv";

/// How far the user is with saving.
#[derive(Debug, Default, PartialEq, Eq)]
enum Step {
    #[default]
    Idle,
    /// A dialog says what the file will hold.
    Telling,
    /// The user chooses the file.
    Choosing,
    /// The file with this name is written.
    Writing(String),
}

/// What became of a file, in a sentence for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SaveOutcome {
    Saved(String),
    Failed(String),
}

/// Leads the user from the button to the written file.
#[derive(Debug)]
pub(super) struct Saving {
    store: Box<dyn RecordStore>,
    step: Step,
}

impl Saving {
    pub(super) fn new(store: Box<dyn RecordStore>) -> Self {
        Self {
            store,
            step: Step::default(),
        }
    }

    /// Begins with what the file will hold, unless a file is being written.
    pub(super) fn begin(&mut self) {
        if self.step == Step::Idle {
            self.step = Step::Telling;
        }
    }

    /// Whether the user has to answer a dialog first.
    pub(super) const fn is_modal(&self) -> bool {
        matches!(self.step, Step::Telling | Step::Choosing)
    }

    /// Shows the present dialog and returns what became of the file.
    pub(super) fn show(
        &mut self,
        ui: &Ui,
        (kit, translator): (&Kit, &Translator),
        recorded: &Recorded,
        project: &mut ProjectFlow,
    ) -> Option<SaveOutcome> {
        // Closing the window asks about the Project, which takes the way to the files over.
        if self.is_modal() && project.is_modal() {
            self.step = Step::Idle;
        }
        match &self.step {
            Step::Idle => {}
            Step::Telling => match tell(ui, kit, translator, recorded) {
                DialogOutcome::Open => {}
                DialogOutcome::Cancelled => self.step = Step::Idle,
                DialogOutcome::Chosen(()) => {
                    project.files().ask(question(translator), None);
                    self.step = Step::Choosing;
                    ui.request_repaint();
                }
            },
            Step::Choosing => match project.files().show(ui, kit, translator) {
                FileAnswer::Waiting => {}
                FileAnswer::Cancelled | FileAnswer::Failed => self.step = Step::Idle,
                FileAnswer::Chosen(file) => {
                    self.step = Step::Writing(file.name());
                    self.store.save(file, recorded.copy());
                }
            },
            Step::Writing(file) => {
                let written = self.store.saved()?;
                let outcome = outcome(written, file, translator);
                self.step = Step::Idle;
                return Some(outcome);
            }
        }
        None
    }
}

/// Says what the file will hold before the user chooses it.
fn tell(ui: &Ui, kit: &Kit, translator: &Translator, recorded: &Recorded) -> DialogOutcome<()> {
    let title = translator.text(MessageId::new("monitor-save-title"));
    let count = whole(u64::try_from(recorded.count()).unwrap_or(u64::MAX));
    let count = Arguments::new().number("count", count);
    let text = translator.text_with(MessageId::new("monitor-save-content"), &count);
    let choose = translator.text(MessageId::new("monitor-save-choose"));
    let cancel = translator.text(MessageId::new("dialog-cancel"));
    Dialog::new("monitor-save", &title, &cancel)
        .description(&text)
        .action(ActionKind::Default, &choose, ())
        .show(ui, kit, |_| {})
}

fn question(translator: &Translator) -> FileQuestion {
    let text = |id| translator.text(id).into_owned();
    FileQuestion {
        purpose: FilePurpose::Save {
            suggested_name: text(MessageId::new("monitor-file-name")),
        },
        title: text(MessageId::new("monitor-save-title")),
        kind: FileKind {
            name: text(MessageId::new("monitor-file-kind")),
            extension: EXTENSION,
        },
    }
}

fn outcome(written: Result<(), RecordProblem>, file: &str, translator: &Translator) -> SaveOutcome {
    let file = Arguments::new().text("file", file);
    let text = |id| translator.text_with(id, &file);
    match written {
        Ok(()) => SaveOutcome::Saved(text(MessageId::new("monitor-saved"))),
        Err(problem) => SaveOutcome::Failed(text(match problem {
            RecordProblem::NoFolder => MessageId::new("monitor-save-no-folder"),
            RecordProblem::Denied => MessageId::new("monitor-save-denied"),
            RecordProblem::NoSpace => MessageId::new("monitor-save-no-space"),
            RecordProblem::NotWritten => MessageId::new("monitor-save-not-written"),
        })),
    }
}
