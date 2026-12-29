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
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Invalid;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::hover;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::state;
use crate::text;

/// A box that shows a value which is not typed into it.
pub(crate) struct FieldBox {
    pub(crate) response: Response,
    /// Where the value goes.
    pub(crate) place: Rect,
    /// The colour of the value.
    pub(crate) colour: Color32,
}

/// Where the label of a field stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelPlace {
    /// Above the field.
    #[default]
    Above,
    /// Before the field, in a column that the fields of a form share.
    Beside,
    /// Before the field over most of the width, for values that are short; above the field where the
    /// label would be cut there.
    Leading,
}

/// The label of a field and its place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FieldLabel<'a> {
    pub(crate) text: &'a str,
    pub(crate) place: LabelPlace,
}

/// How much of the width a label takes beside its field.
const LABEL_SHARE: f32 = 0.4;

/// The same before a field with a short value.
const LEADING_LABEL_SHARE: f32 = 0.6;

impl<'a> FieldLabel<'a> {
    pub(crate) const fn above(text: &'a str) -> Self {
        Self {
            text,
            place: LabelPlace::Above,
        }
    }

    /// Adds the label of the field `id` and, below or beside it, `content`, which gets the label's
    /// id.
    pub(crate) fn show<T>(
        self,
        ui: &mut Ui,
        kit: &Kit,
        id: Id,
        content: impl FnOnce(&mut Ui, Id) -> T,
    ) -> T {
        match self.share(ui, kit) {
            None => {
                let show = |ui: &mut Ui| {
                    let label_id = label(ui, kit, id, self.text);
                    content(ui, label_id)
                };
                ui.vertical(show).inner
            }
            Some(share) => {
                let row = |ui: &mut Ui| {
                    let label_id = self.beside(ui, kit, id, share);
                    let column = |ui: &mut Ui| {
                        ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
                        content(ui, label_id)
                    };
                    ui.vertical(column).inner
                };
                ui.horizontal_top(row).inner
            }
        }
    }

    /// The part of the width that the label takes before the field, or none above it.
    fn share(self, ui: &Ui, kit: &Kit) -> Option<f32> {
        match self.place {
            LabelPlace::Above => None,
            LabelPlace::Beside => Some(LABEL_SHARE),
            LabelPlace::Leading => {
                let gap = kit.length(LengthToken::Space2);
                let room = (ui.available_width() - gap) * LEADING_LABEL_SHARE;
                let line = text::line(ui, self.text, kit.font(TextToken::Body), f32::INFINITY);
                (line.size().x <= room).then_some(LEADING_LABEL_SHARE)
            }
        }
    }

    /// Adds the label in its column, level with the text of the field.
    fn beside(self, ui: &mut Ui, kit: &Kit, id: Id, share: f32) -> Id {
        let gap = kit.length(LengthToken::Space2);
        ui.spacing_mut().item_spacing.x = gap;
        let size = vec2(
            (ui.available_width() - gap) * share,
            kit.length(LengthToken::SizeControl),
        );
        let (_, rect) = ui.allocate_space(size);
        let label_id = id.with("label");
        let line = text::line(ui, self.text, kit.font(TextToken::Body), rect.width());
        let is_cut = line.elided;
        let response = ui.interact(rect, label_id, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), self.text));
        if is_cut {
            response.on_hover_text(self.text);
        }
        text::paint_line(ui, rect, line, kit.colour(ColourToken::TextPrimary));
        label_id
    }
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
    let border = border(ui, error, kit.shows_hover(&response));
    ui.painter().rect(
        rect,
        kit.radius(LengthToken::RadiusControl),
        kit.colour(ColourToken::FieldFillRest),
        kit.stroke(LengthToken::StrokeControl, border),
        StrokeKind::Inside,
    );
    if kit.shows_hover(&response) {
        hover::paint_outline(ui, kit, rect);
    }
    if kit.shows_focus(ui, &response) {
        focus::paint_ring(ui, kit, rect);
    }
    FieldBox {
        response,
        place: rect.shrink2(vec2(kit.inset(), 0.0)),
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

/// A field showed an error in the pass before.
#[derive(Clone, Copy)]
struct ErrorShown;

/// Scrolls once to an error that appears at the focused field.
fn reveal_new_error(ui: &Ui, field: Id, error: Id, place: Rect) {
    let shown: Option<ErrorShown> = state::take(ui, error);
    state::keep(ui, error, ErrorShown);
    if shown.is_none() && focus::focused(ui) == Some(field) {
        ui.scroll_to_rect(place, None);
    }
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
        let error_id = id.with("error");
        let top = ui.next_widget_position();
        error(ui, kit, error_id, text);
        let place = Rect::from_min_max(top, ui.min_rect().max);
        reveal_new_error(ui, id, error_id, place);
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
