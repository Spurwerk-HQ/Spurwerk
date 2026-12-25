// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of parts that the user opens from a file.

use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_project::api::ListedParts;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::list_desk::ListPreview;
use crate::parts_import_dialog::PartsImportDialog;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ProjectFlow;
use crate::project_flow::step::Goal;
use crate::project_flow::step::Step;

impl ProjectFlow {
    /// The opened list.
    pub(crate) const fn listed(&self) -> Option<&Arc<ListedParts>> {
        self.listed.as_ref()
    }

    /// Puts the list away; its file stays.
    pub(crate) fn close_list(&mut self) {
        self.listed = None;
    }

    /// Whether the user has opened a list since the last call.
    pub(crate) const fn take_new_list(&mut self) -> bool {
        std::mem::replace(&mut self.is_list_new, false)
    }

    pub(super) fn choose_parts(&mut self, translator: &Translator) -> Step {
        let importer = self.components.list_importers.first().copied();
        let goal = importer.map(Goal::ImportParts);
        goal.map_or(Step::Idle, |goal| self.choose(goal, translator))
    }

    /// Shows what a list holds, unless the user has opened another dialog since.
    pub(super) fn receive_parts(&mut self, preview: Arc<ListPreview>) {
        if matches!(
            self.step,
            Step::Idle | Step::Opening | Step::ImportingParts(_)
        ) {
            let dialog = PartsImportDialog::new(preview, self.desk.state());
            self.step = Step::ImportingParts(Box::new(dialog));
        }
    }

    pub(super) fn parts_import_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: Box<PartsImportDialog>,
    ) -> Step {
        let outcome = dialog.show(ui, kit, translator);
        if let Some(request) = dialog.take_wanted() {
            self.desk.ask(ProjectRequest::ReadList(request));
            ui.request_repaint();
        }
        match outcome {
            DialogOutcome::Open => return Step::ImportingParts(dialog),
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(listed) => {
                self.listed = Some(Arc::new(listed));
                self.is_list_new = true;
            }
        }
        ui.request_repaint();
        Step::Idle
    }
}
