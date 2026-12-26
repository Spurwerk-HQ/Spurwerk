// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Asking the user for a file: in the platform's dialog, or in one of our own where the platform
//! shows none (design system 13 §14).

use std::path::PathBuf;

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileQuestion;
use spwk_ui_kit::api::Kit;

use crate::path_dialog::PathDialog;
use crate::path_dialog::Places;

/// Puts one question after another.
#[derive(Debug)]
pub(crate) struct FileRequest {
    chooser: Box<dyn FileChooser>,
    places: Box<dyn Places>,
    question: Option<FileQuestion>,
    /// Our own dialog, once the platform shows none.
    dialog: Option<PathDialog>,
    /// The folder of the last file.
    folder: Option<PathBuf>,
}

impl FileRequest {
    pub(crate) const fn new(chooser: Box<dyn FileChooser>, places: Box<dyn Places>) -> Self {
        Self {
            chooser,
            places,
            question: None,
            dialog: None,
            folder: None,
        }
    }

    /// Begins to ask; our own dialog starts in the folder of `near`, or in that of the last file.
    pub(crate) fn ask(&mut self, question: FileQuestion, near: Option<&FileLocation>) {
        if let Some(folder) = near.and_then(|file| file.as_path().parent()) {
            self.folder = Some(folder.to_owned());
        }
        self.question = Some(question.clone());
        self.dialog = None;
        self.chooser.ask(question);
    }

    /// Shows our own dialog where it is needed and returns what the user answered.
    pub(crate) fn show(&mut self, ui: &Ui, kit: &Kit, translator: &Translator) -> FileAnswer {
        let Some(question) = &self.question else {
            return FileAnswer::Cancelled;
        };
        let answer = if let Some(dialog) = &mut self.dialog {
            dialog.show(ui, (kit, translator), question, self.places.as_mut())
        } else {
            match self.chooser.answer() {
                FileAnswer::Failed => {
                    let home = || self.places.home().map(|home| home.as_path().to_owned());
                    let folder = self.folder.clone().or_else(home);
                    self.dialog = Some(PathDialog::new(question, folder));
                    ui.request_repaint();
                    FileAnswer::Waiting
                }
                answer @ (FileAnswer::Waiting | FileAnswer::Cancelled | FileAnswer::Chosen(_)) => {
                    answer
                }
            }
        };
        if answer == FileAnswer::Waiting {
            return answer;
        }
        self.question = None;
        self.dialog = None;
        if let FileAnswer::Chosen(file) = &answer
            && let Some(folder) = file.as_path().parent()
        {
            self.folder = Some(folder.to_owned());
        }
        answer
    }
}
