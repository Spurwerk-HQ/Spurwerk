// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which place of the user guide belongs to what is on the screen (ADR-0019 rule 4).

use eframe::egui::Context;
use eframe::egui::Ui;

use crate::command::Command;
use crate::help::GuideTopic;
use crate::workbench::Workbench;

impl Workbench {
    /// Opens the guide from an open dialog, unless the dialog used the keys itself.
    pub(super) fn help_in_dialog(&mut self, ui: &Ui) {
        let key_map = &self.key_map;
        let is_help = |keys| key_map.command(keys).filter(|one| *one == Command::Guide);
        if spwk_ui_kit::api::take_shortcut(ui, &self.kit, is_help).is_some() {
            self.open_guide(ui);
        }
    }

    /// Opens the guide at the chapter for what is on the screen.
    pub(super) fn open_guide(&mut self, context: &Context) {
        let topic = if !self.notices.is_empty() {
            GuideTopic::Data
        } else if self.project.is_modal() {
            GuideTopic::Project
        } else if self.settings.is_some() {
            GuideTopic::Settings
        } else {
            GuideTopic::Workbench
        };
        self.help.open(context, topic, &self.translator);
    }
}
