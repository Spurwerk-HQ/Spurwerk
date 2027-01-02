// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Choosing what goes into a backup (design system 13 §23).

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::Section;

use crate::backup_desk::DataPart;
use crate::backup_text;

/// What the user wants to do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BackupChoice {
    /// Chooses the file and saves.
    Save,
    /// Adds the Projects of a folder.
    AddFolder,
}

/// What the user can choose from, and what is chosen.
#[derive(Clone, Debug)]
pub(crate) struct BackupDialog {
    parts: Vec<(DataPart, Marked)>,
    projects: Vec<(FileLocation, Marked)>,
}

impl Default for BackupDialog {
    /// Everything of the program and no Project yet.
    fn default() -> Self {
        Self {
            parts: DataPart::ALL.map(|part| (part, Marked::Yes)).into(),
            projects: Vec::new(),
        }
    }
}

impl BackupDialog {
    /// Adds the Projects that are not there yet, and chooses them.
    pub(crate) fn add(&mut self, projects: Vec<FileLocation>) {
        for project in projects {
            if !self.projects.iter().any(|(known, _)| *known == project) {
                self.projects.push((project, Marked::Yes));
            }
        }
    }

    pub(crate) fn chosen_parts(&self) -> Vec<DataPart> {
        chosen(&self.parts).copied().collect()
    }

    pub(crate) fn chosen_projects(&self) -> Vec<FileLocation> {
        chosen(&self.projects).cloned().collect()
    }

    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        source: Option<&FileLocation>,
    ) -> DialogOutcome<BackupChoice> {
        let text = |id| translator.text(id);
        let title = text(MessageId::new("backup-title"));
        let cancel = text(MessageId::new("dialog-cancel"));
        let hint = text(MessageId::new("backup-hint"));
        let save = text(MessageId::new("backup-save"));
        let mut dialog = Dialog::new("backup", &title, &cancel).description(&hint);
        if chosen(&self.parts).next().is_some() || chosen(&self.projects).next().is_some() {
            dialog = dialog.action(ActionKind::Default, &save, BackupChoice::Save);
        }
        let mut choice = None;
        let outcome = dialog.show(ui, kit, |ui| {
            if let Some(source) = source {
                let place = source.as_path().display().to_string();
                let arguments = Arguments::new().text("folder", &place);
                let text = translator.text_with(MessageId::new("backup-source"), &arguments);
                Paragraph::new("source", &text).show(ui, kit);
            }
            Section::new("data", &text(MessageId::new("backup-data"))).show(ui, kit, |ui| {
                for (part, mark) in &mut self.parts {
                    let label = text(backup_text::part(*part));
                    let hint = (*part == DataPart::Collection)
                        .then(|| text(MessageId::new("backup-collection-hint")));
                    let mut check = CheckBox::new(*part, &label);
                    if let Some(hint) = &hint {
                        check = check.hint(hint);
                    }
                    *mark = check.show(ui, kit, *mark).unwrap_or(*mark);
                }
            });
            Section::new("projects", &text(MessageId::new("backup-projects"))).show(
                ui,
                kit,
                |ui| {
                    let hint = text(MessageId::new("backup-projects-hint"));
                    let hint = Paragraph::new("hint", &hint).kind(ParagraphKind::Hint);
                    hint.show(ui, kit);
                    for (index, (project, mark)) in self.projects.iter_mut().enumerate() {
                        let (name, folder) = (project.name(), folder(project));
                        let check = CheckBox::new(index, &name).hint(&folder);
                        *mark = check.show(ui, kit, *mark).unwrap_or(*mark);
                    }
                    let add = text(MessageId::new("backup-add-folder"));
                    if Button::new("add", &add).show(ui, kit).clicked() {
                        choice = Some(BackupChoice::AddFolder);
                    }
                },
            );
        });
        choice.map_or(outcome, DialogOutcome::Chosen)
    }
}

/// What of `choices` the user wants.
pub(crate) fn chosen<T>(choices: &[(T, Marked)]) -> impl Iterator<Item = &T> {
    let chosen = choices.iter().filter(|(_, mark)| *mark == Marked::Yes);
    chosen.map(|(choice, _)| choice)
}

/// The folder of `file` as the user reads it.
fn folder(file: &FileLocation) -> String {
    let folder = file.as_path().parent();
    folder.map_or_else(String::new, |folder| folder.display().to_string())
}
