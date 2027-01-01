// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fields for the paper and for how a plan looks on it.

use eframe::egui::Ui;
use spwk_document::api::Edition;
use spwk_document::api::Orientation;
use spwk_document::api::Paper;
use spwk_document::api::PixelDensity;
use spwk_document_builder::api::PlanColours;
use spwk_document_builder::api::note_pictures;
use spwk_ports_interchange::api::Graphics;
use spwk_ports_interchange::api::PageCount;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::CheckBox;

use super::ExportContext;
use super::ExportDialog;
use super::printed;
use crate::choice::Choice;
use crate::exporters::Format;

impl ExportDialog {
    pub(super) fn paper(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let text = |id| context.translator.text(id).into_owned();
        let papers = Paper::ALL.map(|paper| (paper.name().to_owned(), paper));
        let label = MessageId::new("export-paper");
        if let Some(paper) = Choice::new(label).show(ui, context.look(), papers, self.page.paper) {
            self.page.paper = paper;
        }
        let orientations = [
            (MessageId::new("export-portrait"), Orientation::Portrait),
            (MessageId::new("export-landscape"), Orientation::Landscape),
        ];
        let orientations = orientations.map(|(name, orientation)| (text(name), orientation));
        let label = MessageId::new("export-orientation");
        if let Some(chosen) =
            Choice::new(label).show(ui, context.look(), orientations, self.page.orientation)
        {
            self.page.orientation = chosen;
        }
        let editions = Edition::ALL.map(|edition| {
            let name = match edition {
                Edition::Dark => MessageId::new("export-edition-dark"),
                Edition::Light => MessageId::new("export-edition-light"),
                Edition::DarkContrast => MessageId::new("export-edition-dark-contrast"),
                Edition::LightContrast => MessageId::new("export-edition-light-contrast"),
            };
            (text(name), edition)
        });
        let field = Choice::new(MessageId::new("export-edition"));
        if let Some(chosen) = field.show(ui, context.look(), editions, self.edition) {
            self.edition = chosen;
        }
        self.picture_size(ui, context);
    }

    /// Asks for the size of a picture; a drawing of lines has none.
    fn picture_size(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let Some(Format::Document(exporter)) = self.format(context.exporters) else {
            return;
        };
        if exporter.graphics == Graphics::Vector {
            return;
        }
        let sizes = PixelDensity::ALL
            .map(|density| (printed::picture_size(density, self.page, context), density));
        let field = Choice::new(MessageId::new("export-picture-size"));
        if let Some(density) = field.show(ui, context.look(), sizes, self.density) {
            self.density = density;
        }
    }

    /// The scale, of which only those are offered that the format can hold, and the colours.
    pub(super) fn plan(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let translator = context.translator;
        let printed = self.printed(context);
        let chosen = printed.and_then(|printed| {
            let drawn = printed.document.as_ref()?.scale?;
            let scales = printed.scales.iter();
            let scales = scales.map(|scale| (printed::scale_name(*scale, context), scale.scale));
            let label = MessageId::new("export-scale");
            Choice::new(label).show(ui, context.look(), scales, drawn)
        });
        self.scale = chosen.or(self.scale);
        let label = translator.text(MessageId::new("export-layer-colours"));
        let hint = translator.text(MessageId::new("export-layer-colours-hint"));
        let marked = match self.colours {
            PlanColours::Layers => Marked::Yes,
            PlanColours::Black => Marked::No,
        };
        let field = CheckBox::new("colours", &label).hint(&hint);
        if let Some(marked) = field.show(ui, context.kit, marked) {
            self.colours = match marked {
                Marked::Yes => PlanColours::Layers,
                Marked::No => PlanColours::Black,
            };
        }
        self.pictures(ui, context);
    }

    /// Asks whether the images of the notes are to be printed, if there are any.
    fn pictures(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let Some(Format::Document(exporter)) = self.format(context.exporters) else {
            return;
        };
        if exporter.pages == PageCount::One || note_pictures(context.project).is_empty() {
            return;
        }
        let label = context.translator.text(MessageId::new("export-pictures"));
        let field = CheckBox::new("pictures", &label);
        if let Some(marked) = field.show(ui, context.kit, self.has_pictures) {
            self.has_pictures = marked;
        }
    }
}
