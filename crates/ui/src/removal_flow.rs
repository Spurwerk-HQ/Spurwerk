// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Deleting data of the program, with a backup first (R-NF-15, R-NF-17).

use std::mem;
use std::time::Duration;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::Marked;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::backup_flow::BackupFlow;
use crate::backup_flow::BackupOrder;
use crate::file_request::FileRequest;
use crate::preferences::PreReleaseQuestion;
use crate::removal_desk::RemovableFolder;
use crate::removal_desk::RemovableKind;
use crate::removal_desk::RemovalAnswer;
use crate::removal_desk::RemovalDesk;
use crate::removal_desk::RemovalRequest;
use crate::removal_desk::RemovedFolder;
use crate::removal_dialog;
use crate::removal_dialog::RemovalChoice;
use crate::removal_dialog::RemovalDialog;
use crate::removal_dialog::RemovalPurpose;

/// How often the window asks whether the disk is done.
const POLL: Duration = Duration::from_millis(50);

/// How far the user has come.
#[derive(Debug, Default)]
enum Step {
    #[default]
    Idle,
    /// Waits for what can be deleted.
    Finding(RemovalPurpose),
    Choosing(RemovalDialog),
    /// Backs the folders up one after another, beginning with the last; the question follows.
    BackingUp(RemovalDialog, Vec<RemovableFolder>),
    Removing,
    Done(Vec<RemovedFolder>),
}

/// What a removal uses to save backups.
pub(crate) struct BackupTools<'a> {
    pub(crate) backups: &'a mut BackupFlow,
    pub(crate) files: &'a mut FileRequest,
    /// The Projects that a backup of the data of this version offers.
    pub(crate) projects: &'a [FileLocation],
}

/// The dialogs about deleting data.
#[derive(Debug)]
pub(crate) struct RemovalFlow {
    desk: Box<dyn RemovalDesk>,
    step: Step,
}

impl RemovalFlow {
    pub(crate) const fn new(desk: Box<dyn RemovalDesk>) -> Self {
        Self {
            desk,
            step: Step::Idle,
        }
    }

    /// Looks for what can be deleted and asks about it, if there is anything.
    pub(crate) fn begin(&mut self, purpose: RemovalPurpose) {
        self.desk.ask(match purpose {
            RemovalPurpose::PreReleases => RemovalRequest::FindPreReleases,
            RemovalPurpose::Everything => RemovalRequest::FindAll,
        });
        self.step = Step::Finding(purpose);
    }

    /// Whether nothing is left to do or to say.
    pub(crate) const fn is_idle(&self) -> bool {
        matches!(self.step, Step::Idle)
    }

    pub(crate) const fn has_dialog(&self) -> bool {
        !matches!(self.step, Step::Idle | Step::Finding(_))
    }

    /// Whether a backup is being made, whose dialogs [`show`](Self::show) shows itself.
    pub(crate) const fn is_backing_up(&self) -> bool {
        matches!(self.step, Step::BackingUp(..))
    }

    /// Shows what the user has to answer or read; returns their answer about the next start.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut tools: BackupTools<'_>,
    ) -> Option<PreReleaseQuestion> {
        let mut next_question = None;
        self.step = match mem::take(&mut self.step) {
            Step::Idle => return None,
            step @ (Step::Finding(_) | Step::Removing) => self.wait(ui, step),
            Step::Choosing(mut dialog) => {
                let outcome = dialog.show(ui, kit, translator);
                if matches!(
                    outcome,
                    DialogOutcome::Cancelled | DialogOutcome::Chosen(RemovalChoice::Delete)
                ) {
                    next_question = Some(match dialog.asks_again() {
                        Marked::Yes => PreReleaseQuestion::Wanted,
                        Marked::No => PreReleaseQuestion::Unwanted,
                    });
                }
                self.follow(ui, dialog, outcome, &mut tools)
            }
            Step::BackingUp(dialog, waiting) => {
                back_up(ui, (kit, translator), (dialog, waiting), &mut tools)
            }
            Step::Done(folders) => {
                match removal_dialog::show_result(ui, kit, translator, &folders) {
                    DialogOutcome::Open => Step::Done(folders),
                    DialogOutcome::Cancelled | DialogOutcome::Chosen(()) => {
                        ui.request_repaint();
                        Step::Idle
                    }
                }
            }
        };
        next_question
    }

    fn wait(&mut self, context: &Context, step: Step) -> Step {
        let Some(answer) = self.desk.take_answer() else {
            context.request_repaint_after(POLL);
            return step;
        };
        context.request_repaint();
        match (step, answer) {
            (
                Step::Finding(purpose),
                RemovalAnswer::Found {
                    folders,
                    may_miss_some,
                },
            ) if !folders.is_empty() => {
                Step::Choosing(RemovalDialog::new(purpose, folders, may_miss_some))
            }
            (_, RemovalAnswer::Found { .. }) => Step::Idle,
            (_, RemovalAnswer::Removed(folders)) => Step::Done(folders),
        }
    }

    fn follow(
        &mut self,
        context: &Context,
        dialog: RemovalDialog,
        outcome: DialogOutcome<RemovalChoice>,
        tools: &mut BackupTools<'_>,
    ) -> Step {
        let choice = match outcome {
            DialogOutcome::Open => return Step::Choosing(dialog),
            DialogOutcome::Cancelled => {
                context.request_repaint();
                return Step::Idle;
            }
            DialogOutcome::Chosen(choice) => choice,
        };
        context.request_repaint();
        match choice {
            RemovalChoice::BackUp => {
                let mut waiting: Vec<_> = dialog.chosen().cloned().collect();
                waiting.reverse();
                begin_backup(context, waiting.last(), tools);
                Step::BackingUp(dialog, waiting)
            }
            RemovalChoice::Delete => {
                // The list of the chosen data roots lies in the own folder, which goes last.
                let mut folders: Vec<_> = dialog.chosen().collect();
                folders.sort_by_key(|one| matches!(one.kind, RemovableKind::Own(_)));
                let folders = folders.into_iter().map(|one| one.folder.clone());
                self.desk.ask(RemovalRequest::Remove(folders.collect()));
                Step::Removing
            }
        }
    }
}

fn begin_backup(context: &Context, folder: Option<&RemovableFolder>, tools: &mut BackupTools<'_>) {
    if let Some(folder) = folder {
        let is_own = matches!(folder.kind, RemovableKind::Own(_));
        let projects = if is_own { tools.projects } else { &[] };
        let source = Some(folder.folder.clone());
        tools.backups.save(context, source, projects.to_vec());
    }
}

/// Shows the dialogs of the present backup, then begins the next one. A backup that is given up
/// leads back to the question.
fn back_up(
    ui: &Ui,
    (kit, translator): (&Kit, &Translator),
    (mut dialog, mut waiting): (RemovalDialog, Vec<RemovableFolder>),
    tools: &mut BackupTools<'_>,
) -> Step {
    let order = tools.backups.show(ui, kit, translator, tools.files);
    if let Some(BackupOrder::Tell(text)) = order {
        dialog.note_backup(text);
        let _saved = waiting.pop();
        begin_backup(ui, waiting.last(), tools);
    }
    if tools.backups.has_dialog() {
        Step::BackingUp(dialog, waiting)
    } else {
        ui.request_repaint();
        Step::Choosing(dialog)
    }
}
