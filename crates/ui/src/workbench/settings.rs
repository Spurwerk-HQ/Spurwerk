// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings dialog over the workbench and what a change in it does.

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::ProfileChoice;
use spwk_ui_kit::api::DialogOutcome;

use super::Workbench;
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
            theme_mode: self.preferences.theme_mode,
            control_size: self.preferences.control_size,
            scale: self.preferences.scale,
            display: self.preferences.display,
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
                self.preferences.theme = id;
                self.preferences.theme_mode = ProfileChoice::AsProfile;
                self.apply_theme(ui);
            }
            Change::ThemeMode(mode) => {
                self.preferences.theme_mode = mode;
                self.apply_theme(ui);
            }
            Change::ControlSize(size) => {
                self.preferences.control_size = size;
                self.apply_theme(ui);
            }
            Change::Scale(scale) => {
                self.preferences.scale = scale;
                ui.set_zoom_factor(self.zoom());
            }
            Change::Display(path) => self.preferences.display = path,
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
