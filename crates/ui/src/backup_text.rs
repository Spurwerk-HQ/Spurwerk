// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about backups.

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ProgressBar;

use crate::backup_desk::BackupFailure;
use crate::backup_desk::DataPart;

/// How many names a message lists before it only counts.
const NAMES_SHOWN: usize = 5;

pub(crate) const fn part(part: DataPart) -> MessageId {
    match part {
        DataPart::Settings => MessageId::new("data-settings"),
        DataPart::Collection => MessageId::new("data-collection"),
        DataPart::Catalogue => MessageId::new("data-catalogue"),
        DataPart::Prices => MessageId::new("data-prices"),
        DataPart::Languages => MessageId::new("data-languages"),
        DataPart::Themes => MessageId::new("data-themes"),
    }
}

/// The message `id` about the files `names`, of which it lists the first.
pub(crate) fn with_names(id: MessageId, names: &[String], translator: &Translator) -> String {
    let shown = names.get(..NAMES_SHOWN).unwrap_or(names);
    let files = shown.join(", ");
    let more = names.len().saturating_sub(shown.len());
    let arguments = Arguments::new().text("files", &files);
    translator.text_with(id, &arguments.number("more", Number::whole(more)))
}

fn failure_text(failure: &BackupFailure, translator: &Translator) -> String {
    let id = match failure {
        BackupFailure::Damaged(names) => {
            return with_names(MessageId::new("backup-damaged"), names, translator);
        }
        BackupFailure::InsideData => MessageId::new("backup-inside-data"),
        BackupFailure::NoBackup => MessageId::new("backup-no-backup"),
        BackupFailure::Newer => MessageId::new("backup-newer"),
        BackupFailure::TooLarge => MessageId::new("backup-too-large"),
        BackupFailure::NoSpace => MessageId::new("backup-no-space"),
        BackupFailure::Denied => MessageId::new("backup-denied"),
        BackupFailure::Missing => MessageId::new("backup-missing"),
        BackupFailure::Disk => MessageId::new("backup-disk"),
    };
    translator.text(id).into_owned()
}

/// Says why nothing was done, under the title of what the user wanted.
pub(crate) fn show_failure(
    ui: &Ui,
    kit: &Kit,
    translator: &Translator,
    title: MessageId,
    failure: &BackupFailure,
) -> DialogOutcome<()> {
    let title = translator.text(title);
    let close = translator.text(MessageId::new("dialog-close"));
    let text = failure_text(failure, translator);
    Dialog::new("backup-failure", &title, &close).show(ui, kit, |ui| {
        Paragraph::new("text", &text).show(ui, kit);
    })
}

/// Shows how far the work called `title` is; the user can cancel it.
pub(crate) fn show_progress(
    ui: &Ui,
    kit: &Kit,
    translator: &Translator,
    title: MessageId,
    percent: u8,
) -> DialogOutcome<()> {
    let title = translator.text(title);
    let cancel = translator.text(MessageId::new("dialog-cancel"));
    let arguments = Arguments::new().number("percent", Number::whole(percent.into()));
    let text = translator.text_with(MessageId::new("backup-progress"), &arguments);
    Dialog::new("backup-progress", &title, &cancel).show(ui, kit, |ui| {
        ProgressBar::new("progress", &title, &text).show(ui, kit, percent);
    })
}
