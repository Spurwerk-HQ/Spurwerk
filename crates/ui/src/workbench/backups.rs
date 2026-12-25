// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Backing up and restoring the data of the user from the workbench (R-NF-17).

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;

use super::Workbench;
use crate::backup_flow::BackupOrder;

impl Workbench {
    /// Lets the user choose what is backed up, with the open and the recent Projects.
    pub(super) fn save_backup(&mut self, context: &Context) {
        // The backup reads the settings from the disk.
        self.save();
        let open = self.project.state().open.iter();
        let mut projects: Vec<_> = open.filter_map(|project| project.file.clone()).collect();
        for recent in self.preferences.recent_projects.files() {
            if !projects.contains(recent) {
                projects.push(recent.clone());
            }
        }
        self.backups.save(context, projects);
    }

    /// Shows the dialogs about backups and does what the user wants in them.
    pub(super) fn show_backups(&mut self, ui: &Ui) {
        let files = self.project.files();
        match self.backups.show(ui, &self.kit, &self.translator, files) {
            None => {}
            Some(BackupOrder::Tell(text)) => self.toasts.push(text),
            Some(BackupOrder::Quit) => ui.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    /// Notes the file of the shown Project among the recent ones.
    pub(super) fn follow_recent_projects(&mut self, context: &Context) {
        let recent = &mut self.preferences.recent_projects;
        let file = self.project.state().file.as_ref();
        if file.is_some_and(|file| recent.note(file)) {
            self.note_change(context);
        }
    }
}
