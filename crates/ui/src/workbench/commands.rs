// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the commands do.

use eframe::egui::Ui;
use eframe::egui::ViewportCommand;

use crate::command::Command;
use crate::docking::monitor::Monitor;
use crate::project_desk::ProjectRequest;
use crate::settings_dialog::SettingsDialog;
use crate::workbench::Workbench;

impl Workbench {
    pub(super) fn run(&mut self, ui: &Ui, command: Command, monitors: &dyn Fn() -> Vec<Monitor>) {
        if !command.is_available(self.project.state()) {
            return;
        }
        match command {
            Command::File(command) => self.project.run(ui, command, &self.translator),
            Command::Undo => self.project.ask(ui, ProjectRequest::Undo),
            Command::Redo => self.project.ask(ui, ProjectRequest::Redo),
            Command::FullScreen => {
                let change = self.screen.toggle(ui, &monitors());
                self.note_screen(ui, change);
            }
            Command::Show(workspace) => {
                self.shown = workspace;
                ui.request_repaint();
            }
            Command::Settings => self.settings = Some(SettingsDialog::default()),
            Command::Guide => self.open_guide(ui),
            Command::Quit => ui.send_viewport_cmd(ViewportCommand::Close),
        }
    }
}
