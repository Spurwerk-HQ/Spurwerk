// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The way to a backup.

use spwk_l10n::api::Arguments;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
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
use crate::backup_desk::BackupJob;
use crate::backup_desk::BackupRequest;
use crate::backup_dialog::BackupChoice;
use crate::backup_dialog::BackupDialog;
use crate::backup_text;

/// How far the user has come; every step keeps what is chosen.
#[derive(Debug)]
pub(super) struct SaveStep {
    /// The folder with the data, unless it is that of the running program.
    source: Option<FileLocation>,
    dialog: BackupDialog,
    stage: Stage,
}

#[derive(Debug, Default)]
enum Stage {
    /// Waits for the Projects.
    #[default]
    Finding,
    Choosing,
    PickingFolder,
    PickingTarget,
    Working,
    Failed(BackupFailure),
}

impl SaveStep {
    pub(super) fn new(source: Option<FileLocation>) -> Self {
        Self {
            source,
            dialog: BackupDialog::default(),
            stage: Stage::default(),
        }
    }

    pub(super) fn show(self, tools: &mut Tools<'_>) -> Turn<Self> {
        let Self {
            source,
            mut dialog,
            stage,
        } = self;
        let turn = match stage {
            Stage::Finding => match tools.answer() {
                None => Turn::Wait(Stage::Finding),
                Some(BackupAnswer::Found(projects)) => {
                    dialog.add(projects);
                    Turn::Next(Stage::Choosing)
                }
                Some(answer) => after(&answer, tools),
            },
            Stage::Choosing => {
                match dialog.show(tools.ui, tools.kit, tools.translator, source.as_ref()) {
                    DialogOutcome::Open => Turn::Wait(Stage::Choosing),
                    DialogOutcome::Cancelled => Turn::Done(None),
                    DialogOutcome::Chosen(BackupChoice::AddFolder) => {
                        let title = tools.text(MessageId::new("backup-add-folder-title"));
                        let purpose = FilePurpose::Folder;
                        tools.files.ask(FileQuestion { purpose, title }, None);
                        Turn::Next(Stage::PickingFolder)
                    }
                    DialogOutcome::Chosen(BackupChoice::Save) => {
                        ask_for_target(tools, source.as_ref());
                        Turn::Next(Stage::PickingTarget)
                    }
                }
            }
            Stage::PickingFolder => pick(tools, Stage::PickingFolder, |folder| {
                (BackupRequest::FindProjects(vec![folder]), Stage::Finding)
            }),
            Stage::PickingTarget => pick(tools, Stage::PickingTarget, |target| {
                let job = BackupJob {
                    source: source.clone(),
                    target,
                    parts: dialog.chosen_parts(),
                    projects: dialog.chosen_projects(),
                };
                (BackupRequest::Save(job), Stage::Working)
            }),
            Stage::Working => {
                if let Some(answer) = tools.answer() {
                    after(&answer, tools)
                } else {
                    let title = MessageId::new("backup-title");
                    let percent = tools.desk.percent();
                    let (ui, kit, translator) = (tools.ui, tools.kit, tools.translator);
                    let outcome = backup_text::show_progress(ui, kit, translator, title, percent);
                    if outcome != DialogOutcome::Open {
                        tools.desk.cancel();
                    }
                    Turn::Wait(Stage::Working)
                }
            }
            Stage::Failed(failure) => {
                let title = MessageId::new("backup-failed-title");
                let (ui, kit, translator) = (tools.ui, tools.kit, tools.translator);
                match backup_text::show_failure(ui, kit, translator, title, &failure) {
                    DialogOutcome::Open => Turn::Wait(Stage::Failed(failure)),
                    DialogOutcome::Cancelled | DialogOutcome::Chosen(()) => {
                        Turn::Next(Stage::Choosing)
                    }
                }
            }
        };
        turn.map(|stage| Self {
            source,
            dialog,
            stage,
        })
    }
}

/// Waits for the place that the user chooses, and asks the desk for what `request` makes of it.
fn pick(
    tools: &mut Tools<'_>,
    present: Stage,
    request: impl FnOnce(FileLocation) -> (BackupRequest, Stage),
) -> Turn<Stage> {
    match tools.files.show(tools.ui, tools.kit, tools.translator) {
        FileAnswer::Waiting => {
            tools.ui.request_repaint_after(POLL);
            Turn::Wait(present)
        }
        FileAnswer::Cancelled | FileAnswer::Failed => Turn::Next(Stage::Choosing),
        FileAnswer::Chosen(place) => {
            let (request, next) = request(place);
            tools.desk.ask(request);
            Turn::Next(next)
        }
    }
}

fn ask_for_target(tools: &mut Tools<'_>, source: Option<&FileLocation>) {
    let mut suggested_name = match (tools.today)() {
        Some(date) => {
            // Names of files sort by this form in every language.
            let day = format!("{:04}-{:02}-{:02}", date.year, date.month, date.day);
            let arguments = Arguments::new().text("day", &day);
            let id = MessageId::new("backup-file-name");
            tools.translator.text_with(id, &arguments)
        }
        None => tools.text(MessageId::new("backup-file-name-undated")),
    };
    if let Some(source) = source {
        // Backups of several folders do not replace one another.
        suggested_name.push(' ');
        suggested_name.push_str(&source.name());
    }
    let purpose = FilePurpose::Save {
        kind: tools.backups(),
        suggested_name,
    };
    let title = tools.text(MessageId::new("backup-title"));
    tools.files.ask(FileQuestion { purpose, title }, None);
}

fn after(answer: &BackupAnswer, tools: &Tools<'_>) -> Turn<Stage> {
    match answer {
        BackupAnswer::Saved { file, left_out } => {
            let arguments = Arguments::new().text("file", file);
            let id = MessageId::new("backup-saved");
            let mut text = tools.translator.text_with(id, &arguments);
            if !left_out.is_empty() {
                let id = MessageId::new("backup-left-out");
                text.push('\n');
                text.push_str(&backup_text::with_names(id, left_out, tools.translator));
            }
            Turn::Done(Some(BackupOrder::Tell(text)))
        }
        BackupAnswer::Failed(failure) => Turn::Next(Stage::Failed(failure.clone())),
        BackupAnswer::Found(_)
        | BackupAnswer::State(_)
        | BackupAnswer::Opened(_)
        | BackupAnswer::Taken(_)
        | BackupAnswer::Restored { .. }
        | BackupAnswer::CalledOff
        | BackupAnswer::Cancelled => Turn::Next(Stage::Choosing),
    }
}
