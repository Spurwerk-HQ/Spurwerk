// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings dialog over the workbench and what a change in it does.

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use super::Workbench;
use crate::project_desk::ProjectRequest;
use crate::settings_dialog::Change;
use crate::settings_dialog::SettingsDialog;
use crate::settings_dialog::SettingsView;

impl Workbench {
    /// Shows the settings and puts a change into effect at once; `None` once they are closed.
    pub(super) fn settings_dialog(
        &mut self,
        ui: &Ui,
        mut dialog: SettingsDialog,
    ) -> Option<SettingsDialog> {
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
