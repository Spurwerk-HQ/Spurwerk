// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The text field (design system 11 §1).

use eframe::egui::AsIdSalt;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::TextBuffer;
use eframe::egui::Ui;
use spwk_theme::api::TextToken;

use flieder_egui::inputs::Edit;

use crate::field;
use crate::field::FieldLabel;
use crate::field::LabelPlace;
use crate::keys;
use crate::kit::Kit;
use crate::state;
use crate::text_area::TextArea;
use crate::text_line::TextLine;

/// What the user can do with the value of a field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FieldAccess {
    /// Read and change it.
    #[default]
    Editable,
    /// Read and copy it.
    ReadOnly,
}

/// How much text a field takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextExtent {
    /// One line, which Enter commits.
    #[default]
    Line,
    /// Several lines, the next of which begins with Enter.
    Lines,
}

/// Free text under a label.
#[derive(Clone, Copy, Debug)]
#[must_use = "a field does nothing until it is shown"]
pub struct TextField<'a> {
    key: IdSalt,
    label: FieldLabel<'a>,
    hint: Option<&'a str>,
    error: Option<&'a str>,
    access: FieldAccess,
    extent: TextExtent,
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
            label: FieldLabel::above(label),
            hint: None,
            error: None,
            access: FieldAccess::Editable,
            extent: TextExtent::Line,
        }
    }

    /// Sets where the label stands.
    pub const fn label_place(mut self, place: LabelPlace) -> Self {
        self.label.place = place;
        self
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

    /// Sets how much text the field takes.
    pub const fn extent(mut self, extent: TextExtent) -> Self {
        self.extent = extent;
        self
    }

    /// Adds the field to `ui` over its whole width.
    ///
    /// Returns the new value once the user commits a change, by leaving the field or with Enter in a
    /// field of one line.
    /// Escape goes back to `value`.
    pub fn show(self, ui: &mut Ui, kit: &Kit, value: &str) -> Option<String> {
        let id = ui.make_persistent_id(self.key);
        if self.label.place == LabelPlace::Above
            && self.extent == TextExtent::Line
            && (self.access == FieldAccess::ReadOnly || kit.pose().is_some())
        {
            let mut field = Edit::new(id, self.label.text).error(self.error);
            if let Some(hint) = self.hint {
                field = field.hint(hint);
            }
            return kit.input(ui, |ui| {
                match self.access {
                    FieldAccess::ReadOnly => {
                        let response = field.read_only(ui, value);
                        crate::focus::reveal_input(ui, &response);
                    }
                    FieldAccess::Editable => {
                        let event = field.show(ui, &mut value.to_owned(), value);
                        debug_assert!(event.is_none());
                    }
                }
                None
            });
        }
        self.label.show(ui, kit, id, |ui, label_id| {
            let committed = self.edit(ui, kit, id, value);
            ui.accesskit_node_builder(id, |node| {
                node.clear_label();
                node.push_labelled_by(label_id.accesskit_id());
            });
            field::explain(ui, kit, id, self.error, self.hint);
            committed
        })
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
        let is_entered = match self.extent {
            TextExtent::Line => keys::is_pressed(ui, Key::Enter),
            TextExtent::Lines => {
                if response.has_focus() {
                    // The key began a line and does not also answer the dialog around the field.
                    keys::take(ui, Key::Enter);
                }
                false
            }
        };
        if typed == value {
            return None;
        }

        if response.has_focus() && !is_entered {
            state::keep(ui, id, Draft(typed));
            None
        } else {
            Some(typed)
        }
    }

    /// Draws the line or the lines that hold the text.
    fn line(&self, ui: &mut Ui, kit: &Kit, id: Id, buffer: &mut dyn TextBuffer) -> Response {
        if self.extent == TextExtent::Lines {
            let area = TextArea {
                access: self.access,
                error: self.error,
            };
            return area.show(ui, kit, id, buffer);
        }
        let line = TextLine {
            access: self.access,
            error: self.error,
            font: TextToken::Body,
            unit: None,
            placeholder: "",
        };
        line.show(ui, kit, id, buffer)
    }
}
#[cfg(test)]
mod tests;
