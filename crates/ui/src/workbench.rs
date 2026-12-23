// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The content of the main window.

use eframe::App;
use eframe::Frame;
use eframe::egui::CentralPanel;
use eframe::egui::Ui;

/// The main window's content, which is still empty.
#[derive(Debug)]
pub(crate) struct Workbench;

impl App for Workbench {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |_ui| {});
    }
}
