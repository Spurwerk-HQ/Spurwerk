// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The text field of one line (design system 11 §1).

use eframe::egui::AsIdSalt;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::TextBuffer;
use eframe::egui::Ui;

use crate::field;
use crate::keys;
use crate::kit::Kit;
use crate::state;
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

    /// Whether the user presses Enter in the field, which [`show`](Self::show) adds to `ui` next.
    #[must_use]
    pub fn is_entered(&self, ui: &Ui) -> bool {
        let id = ui.make_persistent_id(self.key);
        ui.memory(|memory| memory.has_focus(id)) && keys::is_pressed(ui, Key::Enter)
    }

    /// Adds the field to `ui` over its whole width.
    ///
    /// Returns the new value once the user commits a change, with Enter or by leaving the field.
    /// Escape goes back to `value`.
    pub fn show(self, ui: &mut Ui, kit: &Kit, value: &str) -> Option<String> {
        let id = ui.make_persistent_id(self.key);
        ui.vertical(|ui| {
            let label_id = field::label(ui, kit, id, self.label);

            let committed = self.edit(ui, kit, id, value);
            ui.accesskit_node_builder(id, |node| {
                node.clear_label();
                node.push_labelled_by(label_id.accesskit_id());
            });
            field::explain(ui, kit, id, self.error, self.hint);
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
        let line = TextLine {
            access: self.access,
            error: self.error,
            placeholder: "",
            mark: None,
            space_at_end: 0.0,
        };
        line.show(ui, kit, id, buffer)
    }
}

#[cfg(test)]
mod tests;
