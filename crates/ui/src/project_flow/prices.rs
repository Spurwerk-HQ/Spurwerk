// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs about the prices of the user.

use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::list_desk::ListPreview;
use crate::price_dialog::PriceChoice;
use crate::price_dialog::PriceDialog;
use crate::price_form::PriceForm;
use crate::price_import_dialog::PriceImportDialog;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ProjectFlow;
use crate::project_flow::step::Goal;
use crate::project_flow::step::Step;

impl ProjectFlow {
    /// Asks for the price that `form` is about.
    pub(crate) fn edit_price(&mut self, context: &Context, form: PriceForm) {
        self.step = Step::Pricing(form, None);
        context.request_repaint();
    }

    /// Shows what a list holds, unless the user has opened another dialog since.
    pub(super) fn receive_prices(&mut self, preview: Arc<ListPreview>) {
        if matches!(
            self.step,
            Step::Idle | Step::Opening | Step::ImportingPrices(_)
        ) {
            let dialog = PriceImportDialog::new(preview, self.desk.state());
            self.step = Step::ImportingPrices(Box::new(dialog));
        }
    }

    pub(super) fn price_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: PriceDialog,
    ) -> Step {
        let importer = self.components.list_importers.first().copied();
        let state = self.desk.state();
        let choice = match dialog.show(ui, (kit, translator), state, importer.is_some()) {
            DialogOutcome::Open => return Step::ListingPrices(dialog),
            DialogOutcome::Cancelled => return Step::Idle,
            DialogOutcome::Chosen(choice) => choice,
        };
        ui.request_repaint();
        let request = match choice {
            PriceChoice::Import => {
                let goal = importer.map(Goal::ImportPrices);
                return goal.map_or(Step::Idle, |goal| self.choose(goal, translator));
            }
            PriceChoice::Change(form) => return Step::Pricing(form, Some(dialog)),
            PriceChoice::Remove(command) => ProjectRequest::ChangePrices(command),
            PriceChoice::Undo => ProjectRequest::UndoPrices,
            PriceChoice::Redo => ProjectRequest::RedoPrices,
        };
        self.desk.ask(request);
        Step::ListingPrices(dialog)
    }

    /// Shows the price of one article, and then the `list` that the user came from.
    pub(super) fn price_form(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        (mut form, list): (PriceForm, Option<PriceDialog>),
    ) -> Step {
        match form.show(ui, kit, translator) {
            DialogOutcome::Open => return Step::Pricing(form, list),
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(command) => {
                self.desk.ask(ProjectRequest::ChangePrices(command));
            }
        }
        ui.request_repaint();
        list.map_or(Step::Idle, Step::ListingPrices)
    }

    pub(super) fn price_import_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: Box<PriceImportDialog>,
    ) -> Step {
        let outcome = dialog.show(ui, kit, translator);
        if let Some(request) = dialog.take_wanted() {
            self.desk.ask(ProjectRequest::ReadList(request));
            ui.request_repaint();
        }
        match outcome {
            DialogOutcome::Open => return Step::ImportingPrices(dialog),
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(command) => {
                self.desk.ask(ProjectRequest::ChangePrices(command));
            }
        }
        ui.request_repaint();
        Step::ListingPrices(PriceDialog::default())
    }
}
