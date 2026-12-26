// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The way back from a backup.

use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::DialogOutcome;

use super::BackupOrder;
use super::POLL;
use super::Tools;
use super::Turn;
use crate::backup_desk::BackupAnswer;
use crate::backup_desk::BackupFailure;
use crate::backup_desk::BackupRequest;
use crate::backup_desk::DataRestore;
use crate::backup_desk::ProjectRestore;
use crate::backup_desk::RestoreJob;
use crate::backup_desk::RestoreState;
use crate::backup_text;
use crate::restore_dialog;
use crate::restore_dialog::RestoreDialog;
use crate::restore_dialog::RestoreStart;

/// How far the user has come.
#[derive(Debug)]
pub(super) enum RestoreStep {
    /// Waits to know how it stands with earlier restores.
    Looking,
    Starting(RestoreState),
    PickingBackup,
    /// Waits until the whole backup is checked.
    Opening,
    Choosing(RestoreDialog),
    PickingFolder(RestoreDialog),
    /// Waits until this is done; without a job, for what an earlier restore left.
    Working(Option<RestoreJob>),
    /// Asks about files that have the names of Projects.
    Asking(RestoreJob, Vec<String>),
    Finished(usize, DataRestore),
    Failed(BackupFailure),
}

impl RestoreStep {
    pub(super) fn show(self, tools: &mut Tools<'_>) -> Turn<Self> {
        let (ui, kit, translator) = (tools.ui, tools.kit, tools.translator);
        match self {
            Self::Looking => match tools.answer() {
                None => Turn::Wait(Self::Looking),
                Some(answer) => after(answer, None, tools),
            },
            Self::Starting(state) => match restore_dialog::show_start(ui, kit, translator, state) {
                DialogOutcome::Open => Turn::Wait(Self::Starting(state)),
                DialogOutcome::Cancelled => Turn::Done(None),
                DialogOutcome::Chosen(RestoreStart::Choose) => ask_for_backup(tools),
                DialogOutcome::Chosen(RestoreStart::Undo) => {
                    tools.desk.ask(BackupRequest::Undo);
                    Turn::Next(Self::Working(None))
                }
                DialogOutcome::Chosen(RestoreStart::CallOff) => {
                    tools.desk.ask(BackupRequest::CallOff);
                    Turn::Next(Self::Working(None))
                }
            },
            Self::PickingBackup => match tools.files.show(ui, kit, translator) {
                FileAnswer::Waiting => {
                    ui.request_repaint_after(POLL);
                    Turn::Wait(Self::PickingBackup)
                }
                FileAnswer::Cancelled | FileAnswer::Failed => Turn::Done(None),
                FileAnswer::Chosen(file) => {
                    tools.desk.ask(BackupRequest::Open(file));
                    Turn::Next(Self::Opening)
                }
            },
            Self::Opening => work(tools, None, Self::Opening),
            Self::Choosing(mut dialog) => match dialog.show(ui, kit, translator) {
                DialogOutcome::Open => Turn::Wait(Self::Choosing(dialog)),
                DialogOutcome::Cancelled => Turn::Done(None),
                DialogOutcome::Chosen(()) => begin(dialog, tools),
            },
            Self::PickingFolder(dialog) => match tools.files.show(ui, kit, translator) {
                FileAnswer::Waiting => {
                    ui.request_repaint_after(POLL);
                    Turn::Wait(Self::PickingFolder(dialog))
                }
                FileAnswer::Cancelled | FileAnswer::Failed => Turn::Next(Self::Choosing(dialog)),
                FileAnswer::Chosen(folder) => {
                    let projects = ProjectRestore {
                        names: dialog.chosen_projects(),
                        folder,
                        existing: None,
                    };
                    let job = RestoreJob {
                        parts: dialog.chosen_parts(),
                        projects: Some(projects),
                    };
                    start(job, tools)
                }
            },
            Self::Working(job) => work(tools, job.clone(), Self::Working(job)),
            Self::Asking(mut job, names) => {
                match restore_dialog::show_taken(ui, kit, translator, &names) {
                    DialogOutcome::Open => Turn::Wait(Self::Asking(job, names)),
                    DialogOutcome::Cancelled => Turn::Done(None),
                    DialogOutcome::Chosen(existing) => {
                        if let Some(projects) = &mut job.projects {
                            projects.existing = Some(existing);
                        }
                        start(job, tools)
                    }
                }
            }
            Self::Finished(projects, data) => {
                match restore_dialog::show_result(ui, kit, translator, projects, data) {
                    DialogOutcome::Open => Turn::Wait(Self::Finished(projects, data)),
                    DialogOutcome::Cancelled => Turn::Done(None),
                    DialogOutcome::Chosen(()) => Turn::Done(Some(BackupOrder::Quit)),
                }
            }
            Self::Failed(failure) => {
                let title = MessageId::new("restore-failed-title");
                match backup_text::show_failure(ui, kit, translator, title, &failure) {
                    DialogOutcome::Open => Turn::Wait(Self::Failed(failure)),
                    DialogOutcome::Cancelled | DialogOutcome::Chosen(()) => Turn::Done(None),
                }
            }
        }
    }
}

/// Shows how far the desk is, until it answers.
fn work(tools: &mut Tools<'_>, job: Option<RestoreJob>, present: RestoreStep) -> Turn<RestoreStep> {
    if let Some(answer) = tools.answer() {
        return after(answer, job, tools);
    }
    let title = if matches!(present, RestoreStep::Opening) {
        MessageId::new("restore-checking")
    } else {
        MessageId::new("restore-title")
    };
    let percent = tools.desk.percent();
    let (ui, kit, translator) = (tools.ui, tools.kit, tools.translator);
    let outcome = backup_text::show_progress(ui, kit, translator, title, percent);
    if outcome != DialogOutcome::Open {
        tools.desk.cancel();
    }
    Turn::Wait(present)
}

fn ask_for_backup(tools: &mut Tools<'_>) -> Turn<RestoreStep> {
    let title = tools.text(MessageId::new("restore-choose-title"));
    let purpose = FilePurpose::Open(tools.backups());
    tools.files.ask(FileQuestion { purpose, title }, None);
    Turn::Next(RestoreStep::PickingBackup)
}

/// Asks for a folder first if Projects are chosen.
fn begin(dialog: RestoreDialog, tools: &mut Tools<'_>) -> Turn<RestoreStep> {
    if dialog.chosen_projects().is_empty() {
        let job = RestoreJob {
            parts: dialog.chosen_parts(),
            projects: None,
        };
        return start(job, tools);
    }
    let title = tools.text(MessageId::new("restore-folder-title"));
    let purpose = FilePurpose::Folder;
    tools.files.ask(FileQuestion { purpose, title }, None);
    Turn::Next(RestoreStep::PickingFolder(dialog))
}

fn start(job: RestoreJob, tools: &mut Tools<'_>) -> Turn<RestoreStep> {
    tools.desk.ask(BackupRequest::Restore(job.clone()));
    Turn::Next(RestoreStep::Working(Some(job)))
}

fn after(
    answer: BackupAnswer,
    job: Option<RestoreJob>,
    tools: &mut Tools<'_>,
) -> Turn<RestoreStep> {
    match answer {
        BackupAnswer::State(state) if state == RestoreState::default() => ask_for_backup(tools),
        BackupAnswer::State(state) => Turn::Next(RestoreStep::Starting(state)),
        BackupAnswer::Opened(contents) => {
            Turn::Next(RestoreStep::Choosing(RestoreDialog::new(contents)))
        }
        BackupAnswer::Taken(names) => match job {
            Some(job) => Turn::Next(RestoreStep::Asking(job, names)),
            None => Turn::Done(None),
        },
        BackupAnswer::Restored { projects, data } => {
            Turn::Next(RestoreStep::Finished(projects, data))
        }
        BackupAnswer::CalledOff => {
            let text = tools.text(MessageId::new("restore-called-off"));
            Turn::Done(Some(BackupOrder::Tell(text)))
        }
        BackupAnswer::Failed(failure) => Turn::Next(RestoreStep::Failed(failure)),
        BackupAnswer::Found(_) | BackupAnswer::Saved { .. } | BackupAnswer::Cancelled => {
            Turn::Done(None)
        }
    }
}
