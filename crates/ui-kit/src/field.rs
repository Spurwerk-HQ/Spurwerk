// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the fields have in common: the label above, the box, and the explanation below
//! (design system 11).

use eframe::egui::Color32;
use eframe::egui::Id;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::accesskit::Invalid;
use eframe::egui::accesskit::Live;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::text;

/// A box that shows a value which is not typed into it.
pub(crate) struct FieldBox {
    pub(crate) response: Response,
    /// Where the value goes.
    pub(crate) place: Rect,
    /// The colour of the value.
    pub(crate) colour: Color32,
}

/// Adds the label above the field `id` and returns the label's id.
pub(crate) fn label(ui: &mut Ui, kit: &Kit, id: Id, label: &str) -> Id {
    ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
    let label_id = id.with("label");
    let style = (TextToken::Body, ColourToken::TextPrimary);
    text::paragraph(ui, kit, label_id, label, style);
    label_id
}

/// The colour of a field's border.
pub(crate) fn border(ui: &Ui, error: Option<&str>, hovered: bool) -> ColourToken {
    if !ui.is_enabled() {
        ColourToken::BorderHairline
    } else if error.is_some() {
        ColourToken::FieldBorderError
    } else if hovered {
        ColourToken::FieldBorderHover
    } else {
        ColourToken::FieldBorderRest
    }
}

/// Adds the box of the field `id` over the whole width, for a value that is not typed.
pub(crate) fn field_box(
    ui: &mut Ui,
    kit: &Kit,
    id: Id,
    error: Option<&str>,
    content_height: f32,
) -> FieldBox {
    let height = kit.length(LengthToken::SizeControl).max(content_height);
    let size = vec2(ui.available_width(), height);
    let (_, rect) = ui.allocate_space(size);
    let response = ui.interact(rect, id, Sense::click());
    let content = if response.enabled() {
        ColourToken::FieldText
    } else {
        ColourToken::TextDisabled
    };
    let border = border(ui, error, response.hovered());
    ui.painter().rect(
        rect,
        kit.radius(LengthToken::RadiusControl),
        kit.colour(ColourToken::FieldFillRest),
        kit.stroke(LengthToken::StrokeControl, border),
        StrokeKind::Inside,
    );
    if kit.shows_hover(&response) || kit.shows_press(&response) {
        crate::hover::paint_outline(ui, kit, rect);
    }
    if response.has_focus() && focus::is_visible(ui) {
        focus::paint_ring(ui, kit, rect);
    }
    FieldBox {
        response,
        place: rect.shrink2(vec2(kit.length(LengthToken::Space2), 0.0)),
        colour: kit.colour(content),
    }
}

/// Adds an error with its mark, announced when it appears.
pub(crate) fn error(ui: &mut Ui, kit: &Kit, id: Id, error: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space1);
        let icon = kit.length(LengthToken::SizeIconSmall);
        let (_, place) = ui.allocate_space(vec2(icon, icon));
        kit.paint_symbol(
            ui.painter(),
            place,
            ColourToken::StatusError,
            |painter, colour| {
                mark::paint(painter, kit, place, Mark::Error, colour);
            },
        );
        let style = (TextToken::Caption, ColourToken::StatusErrorText);
        text::paragraph(ui, kit, id, error, style);
        ui.accesskit_node_builder(id, |node| node.set_live(Live::Polite));
    });
}

/// Adds the error and the hint, which also describe the field to assistive technology.
pub(crate) fn explain(
    ui: &mut Ui,
    kit: &Kit,
    id: Id,
    error_text: Option<&str>,
    hint: Option<&str>,
) {
    if let Some(text) = error_text {
        error(ui, kit, id.with("error"), text);
        ui.accesskit_node_builder(id, |node| node.set_invalid(Invalid::True));
    }
    if let Some(hint) = hint {
        let style = (TextToken::Caption, ColourToken::FieldHint);
        text::paragraph(ui, kit, id.with("hint"), hint, style);
    }

    let parts: Vec<&str> = error_text.into_iter().chain(hint).collect();
    if !parts.is_empty() {
        ui.accesskit_node_builder(id, |node| node.set_description(parts.join("\n")));
    }
}
