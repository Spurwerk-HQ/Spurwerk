// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings dialog over the workbench and what a change in it does.

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::Kit;

use super::OpenDialog;
use super::Workbench;
use crate::measure_text::MeasureForm;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectRequest;
use crate::project_settings_dialog;
use crate::settings_dialog::Change;
use crate::settings_dialog::SettingsDialog;
use crate::settings_dialog::SettingsView;

impl Workbench {
    /// Shows a dialog that the user opened; `None` once it is closed.
    pub(super) fn show_dialog(&mut self, ui: &Ui, dialog: OpenDialog) -> Option<OpenDialog> {
        match dialog {
            OpenDialog::Settings(dialog) => {
                let dialog = self.settings_dialog(ui, dialog);
                dialog.map(OpenDialog::Settings)
            }
            OpenDialog::ProjectSettings => {
                let outcome = self.project_settings_dialog(ui);
                (outcome == DialogOutcome::Open).then_some(OpenDialog::ProjectSettings)
            }
        }
    }

    /// Shows the settings of the Project, each change of which is an edit of its own.
    fn project_settings_dialog(&mut self, ui: &Ui) -> DialogOutcome<()> {
        let state = self.project.state();
        let form = MeasureForm {
            kit: &self.kit,
            translator: &self.translator,
            unit: self.preferences.lengths,
            access: match state.access {
                ProjectAccess::Editable => FieldAccess::Editable,
                ProjectAccess::ReadOnly(_) => FieldAccess::ReadOnly,
            },
            no_value: MessageId::new("value-not-set"),
        };
        let settings = state.project.settings();
        let (outcome, changed) = project_settings_dialog::show(ui, form, settings);
        if let Some(settings) = changed {
            let edit = Edit::ChangeSettings(settings);
            self.project.ask(ui, ProjectRequest::Edit(edit));
        }
        outcome
    }

    /// Shows the settings and puts a change into effect at once; `None` once they are closed.
    fn settings_dialog(&mut self, ui: &Ui, mut dialog: SettingsDialog) -> Option<SettingsDialog> {
        let view = SettingsView {
            kit: &self.kit,
            translator: &self.translator,
            languages: &self.languages,
            themes: &self.themes,
            theme: self.preferences.theme.as_deref(),
            scale: self.preferences.scale,
            display: self.preferences.display,
            wheel: self.preferences.wheel,
            lengths: self.preferences.lengths,
            autosave: self.preferences.autosave,
            key_map: &self.key_map,
            save: self.store.state(),
        };
        let (outcome, change) = dialog.show(ui, &view);
        if let Some(change) = change {
            self.apply(ui, change);
        }
        (outcome == DialogOutcome::Open).then_some(dialog)
    }

    fn apply(&mut self, ui: &Ui, change: Change) {
        match change {
            Change::Language(tag) => {
                let Ok(translator) = Translator::new(&self.languages, &tag) else {
                    return;
                };
                self.translator = translator;
                self.preferences.language = Some(tag);
            }
            Change::Theme(id) => {
                self.preferences.theme = Some(id);
                if let Some(theme) = self.chosen_theme() {
                    self.kit = Kit::new(theme.clone(), self.kit.platform());
                    self.kit.install(ui);
                }
            }
            Change::Scale(scale) => {
                self.preferences.scale = scale;
                ui.set_zoom_factor(scale.factor());
            }
            Change::Display(path) => self.preferences.display = path,
            Change::Wheel(wheel) => self.preferences.wheel = wheel,
            Change::Lengths(unit) => self.preferences.lengths = unit,
            Change::Autosave(autosave) => {
                self.preferences.autosave = autosave;
                self.project.ask(ui, ProjectRequest::Autosave(autosave));
            }
            Change::Shortcut(command, keys) => self.key_map.set(command, keys),
            Change::RestoreShortcuts => self.key_map.restore(),
        }
        self.preferences
            .shortcuts
            .clone_from(self.key_map.changes());
        self.save();
        ui.request_repaint();
    }
}
