// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Project name and the single line above a calibrated plan.

use eframe::egui::Ui;
use spwk_document_layout::api::LayoutError;
use spwk_ports_interchange::api::FindingPolicy;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::DraftField;
use spwk_ui_kit::api::EditEvent;
use spwk_ui_kit::api::EditResponse;
use spwk_ui_kit::api::TextField;

use super::ExportContext;
use super::ExportDialog;
use crate::exporters::Format;

impl ExportDialog {
    /// Asks for the title that the Project lacks (ADR-0013 rule 9).
    pub(super) fn title_field(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let Some(Format::Document(exporter)) = self.format(context.exporters) else {
            return;
        };
        if !context.project.settings().title().trim().is_empty() {
            return;
        }
        let translator = context.translator;
        let label = translator.text(MessageId::new("export-document-title"));
        let hint = translator.text(MessageId::new("export-title-advised"));
        let needed = translator.text(MessageId::new("export-title-needed"));
        let shown = self.title.as_deref().unwrap_or_default();
        let is_refused = shown.trim().is_empty() && exporter.findings == FindingPolicy::Refuse;
        let field = TextField::new("title", &label)
            .hint(&hint)
            .error(is_refused.then_some(needed.as_ref()));
        if let Some(title) = field.show(ui, context.kit, shown) {
            self.title = Some(title);
        }
    }

    /// Requests a separate title only for a plan with a fixed drawing field.
    pub(super) fn sheet_title_field(
        &mut self,
        ui: &mut Ui,
        context: ExportContext<'_>,
    ) -> EditResponse {
        let Some(printed) = self.printed(context) else {
            return EditResponse::default();
        };
        let required = matches!(printed.layout, Err(LayoutError::SheetTitleRequired));
        let document = printed.document.as_ref();
        if !required && document.is_none_or(|one| one.sheet_title.is_none()) {
            return EditResponse::default();
        }
        let translator = context.translator;
        let label = translator.text(MessageId::new("export-sheet-title"));
        let hint = translator.text(MessageId::new("export-sheet-hint"));
        let error = translator.text(MessageId::new("export-sheet-needed"));
        let id = ui.make_persistent_id("sheet-title");
        let field = DraftField::new(id, &label)
            .hint(&hint)
            .error(required.then_some(error.as_ref()));
        let edit = field.show_editor(ui, &mut self.sheet_title, &self.saved_sheet_title);
        spwk_ui_kit::api::reveal_input(ui, &edit.response);
        if edit.decision.event == Some(EditEvent::Commit) {
            self.saved_sheet_title.clone_from(&self.sheet_title);
        }
        edit.decision
    }
}
