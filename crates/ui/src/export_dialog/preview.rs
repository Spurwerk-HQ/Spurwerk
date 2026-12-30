// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The pages of the document beside the choices (design system 17 §4).

use eframe::egui::Ui;
use eframe::egui::Vec2;
use spwk_document_layout::api::LayoutError;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;

use crate::choice::Choice;
use crate::export_dialog::ExportContext;
use crate::export_dialog::ExportDialog;
use crate::export_dialog::losses::Losses;
use crate::exporters::Format;
use crate::page_preview;

/// The share of the window's height that the preview takes.
const PREVIEW_HEIGHT: f32 = 0.65;

impl ExportDialog {
    pub(super) fn preview(&mut self, ui: &mut Ui, context: ExportContext<'_>, width: f32) {
        let (kit, translator) = context.look();
        let size = Vec2::new(width, ui.content_rect().height() * PREVIEW_HEIGHT);
        self.print(context);
        let result = self.printed.as_ref().map(|one| one.layout.as_ref());
        let Some((layout, page)) = result
            .and_then(Result::ok)
            .and_then(|one| Some((one, one.pages.get(self.shown_page)?)))
        else {
            let (text, kind) = match result {
                None => (MessageId::new("export-no-preview"), ParagraphKind::Hint),
                Some(Err(LayoutError::SheetTitleRequired)) => {
                    (MessageId::new("export-sheet-preview"), ParagraphKind::Error)
                }
                Some(Err(LayoutError::FigureTooLarge)) => {
                    (MessageId::new("export-no-fit"), ParagraphKind::Error)
                }
                Some(Ok(_) | Err(_)) => {
                    (MessageId::new("export-layout-failed"), ParagraphKind::Error)
                }
            };
            Paragraph::new("no-preview", &translator.text(text))
                .kind(kind)
                .show(ui, kit);
            if let Some(Format::Project(exporter)) = self.format(context.exporters) {
                Losses::keep(&mut self.losses, exporter, context.project).show(ui, context);
            }
            return;
        };
        self.images.prepare(ui, layout);
        let count = layout.pages.len();
        let numbered = |id, place: usize| {
            let arguments = Arguments::new()
                .number("page", Number::whole(place + 1))
                .number("pages", Number::whole(count));
            translator.text_with(id, &arguments)
        };
        let name = numbered(MessageId::new("export-preview"), self.shown_page);
        page_preview::show(ui, kit, &name, (layout, page, &self.images), size);
        if count > 1 {
            let pages =
                (0..count).map(|place| (numbered(MessageId::new("export-page"), place), place));
            let pages: Vec<_> = pages.collect();
            let label = MessageId::new("export-shown-page");
            if let Some(page) = Choice::new(label).show(ui, context.look(), pages, self.shown_page)
            {
                self.shown_page = page;
            }
        }
    }
}
