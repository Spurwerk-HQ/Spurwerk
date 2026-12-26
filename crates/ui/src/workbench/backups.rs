// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Backing up and restoring the data of the user from the workbench (R-NF-17).

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;

use super::Workbench;
use crate::backup_flow::BackupOrder;
use crate::preferences::PreReleaseQuestion;
use crate::removal_flow::BackupTools;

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
        self.backups.save(context, None, projects);
    }

    /// Offers to delete the data of other pre-releases, once nothing else is shown.
    pub(super) fn show_removal(&mut self, ui: &Ui) {
        if !self.removal.has_dialog() && self.has_dialog() {
            return;
        }
        let tools = BackupTools {
            backups: &mut self.backups,
            files: self.project.files(),
            projects: &[],
        };
        let next_start = self.removal.show(ui, &self.kit, &self.translator, tools);
        if next_start == Some(PreReleaseQuestion::Unwanted) {
            self.preferences.pre_release_question = PreReleaseQuestion::Unwanted;
            self.note_change(ui);
        }
    }

    /// Shows the dialogs about backups and does what the user wants in them.
    pub(super) fn show_backups(&mut self, ui: &Ui) {
        if self.removal.is_backing_up() {
            return;
        }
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
