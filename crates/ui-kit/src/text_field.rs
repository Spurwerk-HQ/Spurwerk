// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The text field of one line (design system 11 §1).

use eframe::egui::Align2;
use eframe::egui::AsIdSalt;
use eframe::egui::EventFilter;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Margin;
use eframe::egui::Response;
use eframe::egui::Stroke;
use eframe::egui::TextBuffer;
use eframe::egui::TextEdit;
use eframe::egui::Ui;
use eframe::egui::accesskit::Invalid;
use eframe::egui::accesskit::Live;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::state;
use crate::text;

/// What the user can do with the value of a field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FieldAccess {
    /// Read and change it.
    #[default]
    Editable,
    /// Read and copy it.
    ReadOnly,
}

/// One line of free text under a label.
#[derive(Clone, Copy, Debug)]
#[must_use = "a field does nothing until it is shown"]
pub struct TextField<'a> {
    key: IdSalt,
    label: &'a str,
    hint: Option<&'a str>,
    error: Option<&'a str>,
    access: FieldAccess,
}

/// What the user has typed and not committed yet.
#[derive(Clone)]
struct Draft(String);

impl<'a> TextField<'a> {
    /// A field with a key that is unique among the elements beside it and the same in every
    /// frame.
    pub fn new(key: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            hint: None,
            error: None,
            access: FieldAccess::Editable,
        }
    }

    /// Explains below the field what belongs into it.
    pub const fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Says below the field what is wrong with its value.
    pub const fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    /// Sets what the user can do with the value.
    pub const fn access(mut self, access: FieldAccess) -> Self {
        self.access = access;
        self
    }

    /// Adds the field to `ui` over its whole width.
    ///
    /// Returns the new value once the user commits a change, with Enter or by leaving the field.
    /// Escape goes back to `value`.
    pub fn show(self, ui: &mut Ui, kit: &Kit, value: &str) -> Option<String> {
        let id = ui.make_persistent_id(self.key);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
            let label_id = id.with("label");
            let style = (TextToken::Body, ColourToken::TextPrimary);
            text::paragraph(ui, kit, label_id, self.label, style);

            let committed = self.edit(ui, kit, id, value);
            ui.accesskit_node_builder(id, |node| {
                node.clear_label();
                node.push_labelled_by(label_id.accesskit_id());
            });
            self.explain(ui, kit, id);
            committed
        })
        .inner
    }

    fn edit(&self, ui: &mut Ui, kit: &Kit, id: Id, value: &str) -> Option<String> {
        if self.access == FieldAccess::ReadOnly {
            let mut shown = value;
            self.line(ui, kit, id, &mut shown);
            return None;
        }

        let draft: Option<Draft> = state::take(ui, id);
        let mut typed = match draft {
            Some(_) if ui.memory(|memory| memory.has_focus(id)) && keys::take_cancel(ui, kit) => {
                value.to_owned()
            }
            Some(Draft(typed)) => typed,
            None => value.to_owned(),
        };
        let response = self.line(ui, kit, id, &mut typed);
        if typed == value {
            return None;
        }

        if response.has_focus() && !keys::is_pressed(ui, Key::Enter) {
            state::keep(ui, id, Draft(typed));
            None
        } else {
            Some(typed)
        }
    }

    /// Draws the line that holds the text.
    fn line(&self, ui: &mut Ui, kit: &Kit, id: Id, buffer: &mut dyn TextBuffer) -> Response {
        let hovered = ui.read_response(id).is_some_and(|last| last.hovered());
        let border = match self.access {
            FieldAccess::ReadOnly => Stroke {
                color: kit.colour(ColourToken::FieldFillRest),
                ..kit.stroke(LengthToken::StrokeControl, ColourToken::FieldBorderRest)
            },
            FieldAccess::Editable => {
                kit.stroke(LengthToken::StrokeControl, self.border(ui, hovered))
            }
        };
        let content = if ui.is_enabled() {
            ColourToken::FieldText
        } else {
            ColourToken::TextDisabled
        };
        let padding = kit.length(LengthToken::Space2) - border.width;
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::FieldFillRest))
            .stroke(border)
            .corner_radius(kit.radius(LengthToken::RadiusControl))
            .inner_margin(Margin::from(vec2(padding, 0.0)));
        let response = TextEdit::singleline(buffer)
            .id(id)
            .font(kit.font(TextToken::Body))
            .text_color(kit.colour(content))
            .frame(frame)
            .min_size(vec2(0.0, kit.length(LengthToken::SizeControl)))
            .desired_width(f32::INFINITY)
            .align(Align2::LEFT_CENTER)
            .event_filter(EventFilter {
                tab: false,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            })
            .return_key(None)
            .show(ui)
            .response
            .response;
        if response.has_focus() {
            focus::paint_ring(ui, kit, response.rect);
        }
        response
    }

    fn border(&self, ui: &Ui, hovered: bool) -> ColourToken {
        if !ui.is_enabled() {
            ColourToken::BorderHairline
        } else if self.error.is_some() {
            ColourToken::FieldBorderError
        } else if hovered {
            ColourToken::FieldBorderHover
        } else {
            ColourToken::FieldBorderRest
        }
    }

    /// Adds the error and the hint, which also describe the field to assistive technology.
    fn explain(&self, ui: &mut Ui, kit: &Kit, id: Id) {
        if let Some(error) = self.error {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space1);
                let icon = kit.length(LengthToken::SizeIconSmall);
                let (_, place) = ui.allocate_space(vec2(icon, icon));
                let colour = kit.colour(ColourToken::StatusError);
                mark::paint(ui.painter(), kit, place, Mark::Error, colour);
                let style = (TextToken::Caption, ColourToken::StatusErrorText);
                let message = text::paragraph(ui, kit, id.with("error"), error, style);
                ui.accesskit_node_builder(message.id, |node| node.set_live(Live::Polite));
            });
            ui.accesskit_node_builder(id, |node| node.set_invalid(Invalid::True));
        }
        if let Some(hint) = self.hint {
            let style = (TextToken::Caption, ColourToken::FieldHint);
            text::paragraph(ui, kit, id.with("hint"), hint, style);
        }

        let parts: Vec<&str> = self.error.into_iter().chain(self.hint).collect();
        if !parts.is_empty() {
            ui.accesskit_node_builder(id, |node| node.set_description(parts.join("\n")));
        }
    }
}

#[cfg(test)]
mod tests;
