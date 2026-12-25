// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Choosing what comes back from a backup (design system 13 §23).

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Date;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::Section;

use crate::backup_desk::BackupContents;
use crate::backup_desk::DataPart;
use crate::backup_desk::DataRestore;
use crate::backup_desk::ExistingProjects;
use crate::backup_desk::RestoreState;
use crate::backup_desk::SavedProject;
use crate::backup_dialog::chosen;
use crate::backup_text;

/// What the user can choose from, and what is chosen.
#[derive(Clone, Debug)]
pub(crate) struct RestoreDialog {
    /// When and by which version the backup was made, unless it does not tell.
    contents: BackupContents,
    parts: Vec<((DataPart, usize), Marked)>,
    projects: Vec<(SavedProject, Marked)>,
}

impl RestoreDialog {
    /// Chooses everything except parts without files, which would only take something away.
    pub(crate) fn new(contents: BackupContents) -> Self {
        let parts = contents.parts.iter().map(|part| {
            let has_files = part.1 > 0;
            (*part, Marked::when(has_files))
        });
        let projects = contents.projects.iter().cloned();
        Self {
            parts: parts.collect(),
            projects: projects.map(|project| (project, Marked::Yes)).collect(),
            contents,
        }
    }

    pub(crate) fn chosen_parts(&self) -> Vec<DataPart> {
        chosen(&self.parts).map(|(part, _)| *part).collect()
    }

    /// The names of the chosen Projects.
    pub(crate) fn chosen_projects(&self) -> Vec<String> {
        let projects = chosen(&self.projects);
        projects.map(|project| project.name.clone()).collect()
    }

    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> DialogOutcome<()> {
        let text = |id| translator.text(id);
        let title = text(MessageId::new("restore-title"));
        let cancel = text(MessageId::new("dialog-cancel"));
        let restore = text(MessageId::new("restore-start"));
        let origin = self.origin(translator);
        let mut dialog = Dialog::new("restore", &title, &cancel).description(&origin);
        if chosen(&self.parts).next().is_some() || chosen(&self.projects).next().is_some() {
            dialog = dialog.action(ActionKind::Default, &restore, ());
        }
        dialog.show(ui, kit, |ui| {
            if !self.parts.is_empty() {
                let label = text(MessageId::new("backup-data"));
                Section::new("data", &label).show(ui, kit, |ui| {
                    let hint = text(MessageId::new("restore-data-hint"));
                    let hint = Paragraph::new("hint", &hint).kind(ParagraphKind::Hint);
                    hint.show(ui, kit);
                    for ((part, files), mark) in &mut self.parts {
                        let label = text(backup_text::part(*part));
                        let count = Arguments::new().number("count", Number::whole(*files));
                        let count = translator.text_with(MessageId::new("restore-files"), &count);
                        let check = CheckBox::new(*part, &label).hint(&count);
                        *mark = check.show(ui, kit, *mark).unwrap_or(*mark);
                    }
                });
            }
            if !self.projects.is_empty() {
                let label = text(MessageId::new("backup-projects"));
                Section::new("projects", &label).show(ui, kit, |ui| {
                    let hint = text(MessageId::new("restore-projects-hint"));
                    let hint = Paragraph::new("hint", &hint).kind(ParagraphKind::Hint);
                    hint.show(ui, kit);
                    for (index, (project, mark)) in self.projects.iter_mut().enumerate() {
                        let check = CheckBox::new(index, &project.name).hint(&project.folder);
                        *mark = check.show(ui, kit, *mark).unwrap_or(*mark);
                    }
                });
            }
        })
    }

    /// When and by which version the backup was made.
    fn origin(&self, translator: &Translator) -> String {
        let arguments = Arguments::new().text("version", &self.contents.version);
        let Some(date) = self.contents.date else {
            return translator.text_with(MessageId::new("restore-origin-undated"), &arguments);
        };
        let date = Date {
            year: date.year,
            month: date.month,
            day: date.day,
        };
        translator.text_with(
            MessageId::new("restore-origin"),
            &arguments.date("date", date),
        )
    }
}

/// How the user wants to begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RestoreStart {
    /// With the file of a backup.
    Choose,
    /// By taking the last restore back.
    Undo,
    /// By giving up what is due.
    CallOff,
}

/// Asks how to begin where an earlier restore can be undone or is due.
pub(crate) fn show_start(
    ui: &Ui,
    kit: &Kit,
    translator: &Translator,
    state: RestoreState,
) -> DialogOutcome<RestoreStart> {
    let text = |id| translator.text(id);
    let title = text(MessageId::new("restore-title"));
    let cancel = text(MessageId::new("dialog-cancel"));
    let choose = text(MessageId::new("restore-choose"));
    let undo = text(MessageId::new("restore-undo"));
    let call_off = text(MessageId::new("restore-call-off"));
    let mut dialog = Dialog::new("restore-start", &title, &cancel).action(
        ActionKind::Default,
        &choose,
        RestoreStart::Choose,
    );
    if state.can_undo {
        dialog = dialog.action(ActionKind::Standard, &undo, RestoreStart::Undo);
    }
    if state.is_due {
        dialog = dialog.action(ActionKind::Standard, &call_off, RestoreStart::CallOff);
    }
    dialog.show(ui, kit, |ui| {
        if state.is_due {
            Paragraph::new("due", &text(MessageId::new("restore-is-due"))).show(ui, kit);
        }
        if state.can_undo {
            Paragraph::new("undo", &text(MessageId::new("restore-can-undo"))).show(ui, kit);
        }
    })
}

/// Asks what happens to files that have the names of Projects in the backup.
pub(crate) fn show_taken(
    ui: &Ui,
    kit: &Kit,
    translator: &Translator,
    names: &[String],
) -> DialogOutcome<ExistingProjects> {
    let text = |id| translator.text(id);
    let title = text(MessageId::new("restore-taken-title"));
    let cancel = text(MessageId::new("dialog-cancel"));
    let keep = text(MessageId::new("restore-taken-keep"));
    let rename = text(MessageId::new("restore-taken-rename"));
    let description = backup_text::with_names(MessageId::new("restore-taken"), names, translator);
    Dialog::new("restore-taken", &title, &cancel)
        .kind(DialogKind::Confirmation)
        .description(&description)
        .action(ActionKind::Standard, &keep, ExistingProjects::Keep)
        .action(ActionKind::Standard, &rename, ExistingProjects::Rename)
        .show(ui, kit, |_| ())
}

/// Says what is restored and offers to end the program where the data waits for its next start.
pub(crate) fn show_result(
    ui: &Ui,
    kit: &Kit,
    translator: &Translator,
    projects: usize,
    data: DataRestore,
) -> DialogOutcome<()> {
    let text = |id| translator.text(id);
    let title = text(MessageId::new("restore-done-title"));
    let quit = text(MessageId::new("restore-quit"));
    let close = match data {
        DataRestore::None => text(MessageId::new("dialog-close")),
        DataRestore::AtNextStart => text(MessageId::new("restore-later")),
    };
    let mut dialog = Dialog::new("restore-done", &title, &close);
    if data == DataRestore::AtNextStart {
        dialog = dialog.action(ActionKind::Default, &quit, ());
    }
    dialog.show(ui, kit, |ui| {
        if projects > 0 {
            let count = Arguments::new().number("count", Number::whole(projects));
            let count = translator.text_with(MessageId::new("restore-projects-done"), &count);
            Paragraph::new("projects", &count).show(ui, kit);
        }
        if data == DataRestore::AtNextStart {
            Paragraph::new("data", &text(MessageId::new("restore-data-done"))).show(ui, kit);
        }
    })
}
