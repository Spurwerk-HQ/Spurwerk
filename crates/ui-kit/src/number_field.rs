// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The field for a number with its unit (design system 11 §2).

use std::fmt::Debug;
use std::ops::RangeInclusive;

use eframe::egui::AsIdSalt;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Ui;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::Role;
use spwk_theme::api::TextToken;

use crate::field;
use crate::field::FieldLabel;
use crate::field::LabelPlace;
use crate::keys;
use crate::kit::Kit;
use crate::state;
use crate::text_field::FieldAccess;
use crate::text_line::TextLine;

/// How a number stands in its field.
pub trait NumberText: Debug {
    /// Writes a value without its unit.
    fn write(&self, value: f64) -> String;
    /// Reads what the user typed, which may name another unit.
    fn read(&self, typed: &str) -> Option<f64>;
    /// The unit that stands behind the value, or an empty text.
    fn unit(&self) -> &str;
}

/// What a number field says about its value.
#[derive(Clone, Copy, Debug)]
pub struct NumberMessages<'a> {
    /// Stands in the field while it has no value of its own, such as "Mixed".
    pub no_value: &'a str,
    /// Says that the field cannot read what the user typed.
    pub unreadable: &'a str,
    /// Says which values the field takes.
    pub out_of_range: &'a str,
}

/// A number under or beside a label.
#[derive(Clone, Debug)]
#[must_use = "a field does nothing until it is shown"]
pub struct NumberField<'a> {
    key: IdSalt,
    label: FieldLabel<'a>,
    text: &'a dyn NumberText,
    messages: NumberMessages<'a>,
    range: RangeInclusive<f64>,
    step: f64,
    access: FieldAccess,
}

/// What the user has typed and what is wrong with it.
#[derive(Clone)]
struct Draft {
    typed: String,
    /// The value that the field had.
    instead_of: Option<f64>,
    problem: Option<Problem>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Problem {
    Unreadable,
    OutOfRange,
}

/// What becomes of an empty field.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Emptied {
    /// It has no value.
    Taken,
    /// It is an error like any other text that is no number.
    Refused,
}

/// How many steps Page Up and Page Down go.
const LARGE_STEPS: f64 = 10.0;

impl<'a> NumberField<'a> {
    /// A field for any number with a key that is unique among the elements beside it and the same
    /// in every frame. A field that shows another object in the next frame needs another key.
    pub fn new(
        key: impl AsIdSalt,
        label: &'a str,
        text: &'a dyn NumberText,
        messages: NumberMessages<'a>,
    ) -> Self {
        Self {
            key: IdSalt::new(key),
            label: FieldLabel::above(label),
            text,
            messages,
            range: f64::MIN..=f64::MAX,
            step: 1.0,
            access: FieldAccess::Editable,
        }
    }

    /// Sets where the label stands.
    pub const fn label_place(mut self, place: LabelPlace) -> Self {
        self.label.place = place;
        self
    }

    /// Sets the values that the field takes.
    pub const fn range(mut self, range: RangeInclusive<f64>) -> Self {
        self.range = range;
        self
    }

    /// Sets how far the arrow keys change the value.
    pub const fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Sets what the user can do with the value.
    pub const fn access(mut self, access: FieldAccess) -> Self {
        self.access = access;
        self
    }

    /// Adds the field to `ui` over its whole width, empty for no value.
    ///
    /// Returns the new value once the user commits a change with Enter, by leaving the field or
    /// with an arrow key. Escape goes back to `value`.
    pub fn show(self, ui: &mut Ui, kit: &Kit, value: Option<f64>) -> Option<f64> {
        self.follow(ui, kit, value, Emptied::Refused).flatten()
    }

    /// As [`show`](Self::show), but the user can also empty the field.
    ///
    /// Returns `Some(None)` once the user commits an empty field that had a value.
    pub fn show_clearable(self, ui: &mut Ui, kit: &Kit, value: Option<f64>) -> Option<Option<f64>> {
        self.follow(ui, kit, value, Emptied::Taken)
    }

    /// The value that the user commits, if it is another one.
    #[expect(
        clippy::option_option,
        reason = "no change differs from the change to no value"
    )]
    fn follow(
        self,
        ui: &mut Ui,
        kit: &Kit,
        value: Option<f64>,
        emptied: Emptied,
    ) -> Option<Option<f64>> {
        let id = ui.make_persistent_id(self.key);
        self.label.show(ui, kit, id, |ui, label_id| {
            let shown = value.map_or_else(String::new, |value| self.text.write(value));
            let draft: Option<Draft> = state::take(ui, id);
            let draft = draft.filter(|draft| draft.instead_of == value);
            let mut draft = draft.unwrap_or_else(|| Draft {
                typed: shown.clone(),
                instead_of: value,
                problem: None,
            });
            let stepped = self.step_by_key(ui, id, &draft.typed, value);
            if let Some(stepped) = stepped {
                draft.typed = self.text.write(stepped);
                draft.problem = None;
            } else if ui.memory(|memory| memory.has_focus(id))
                && draft.typed != shown
                && keys::take_cancel(ui, kit)
            {
                draft.typed.clone_from(&shown);
                draft.problem = None;
            }

            let before = draft.typed.clone();
            let line = TextLine {
                access: self.access,
                error: draft.problem.map(|problem| self.message(problem)),
                font: TextToken::Number,
                unit: Some(self.text.unit()).filter(|unit| !unit.is_empty()),
                placeholder: self.messages.no_value,
                mark: None,
                space_at_end: 0.0,
            };
            let response = match self.access {
                FieldAccess::Editable => line.show(ui, kit, id, &mut draft.typed),
                FieldAccess::ReadOnly => line.show(ui, kit, id, &mut shown.as_str()),
            };
            if draft.typed != before {
                draft.problem = None;
            }

            let is_done = !response.has_focus() || keys::is_pressed(ui, Key::Enter);
            let mut committed = stepped.map(Some);
            if stepped.is_none() && is_done && draft.typed != shown {
                let is_emptied = draft.typed.trim().is_empty();
                if emptied == Emptied::Taken && is_emptied {
                    committed = Some(None);
                } else {
                    match self.check(&draft.typed) {
                        Ok(number) => committed = Some(Some(number)),
                        Err(problem) => draft.problem = Some(problem),
                    }
                }
            }
            self.expose(ui, id, value);
            ui.accesskit_node_builder(id, |node| {
                node.clear_label();
                node.push_labelled_by(label_id.accesskit_id());
            });
            let error = draft.problem.map(|problem| self.message(problem));
            field::explain(ui, kit, id, error, None);
            if committed.is_none() && draft.typed != shown {
                state::keep(ui, id, draft);
            }
            committed.filter(|number| *number != value)
        })
    }

    const fn message(&self, problem: Problem) -> &'a str {
        match problem {
            Problem::Unreadable => self.messages.unreadable,
            Problem::OutOfRange => self.messages.out_of_range,
        }
    }

    fn check(&self, typed: &str) -> Result<f64, Problem> {
        let number = self.text.read(typed).ok_or(Problem::Unreadable)?;
        if self.range.contains(&number) {
            Ok(number)
        } else {
            Err(Problem::OutOfRange)
        }
    }

    /// The value after the keys and the requests of assistive technology that change it by steps.
    fn step_by_key(&self, ui: &Ui, id: Id, typed: &str, value: Option<f64>) -> Option<f64> {
        if self.access == FieldAccess::ReadOnly || !ui.is_enabled() {
            return None;
        }
        let asked = |action| ui.input(|input| input.has_accesskit_action_request(id, action));
        let mut steps = 0.0;
        if asked(Action::Increment) {
            steps += 1.0;
        }
        if asked(Action::Decrement) {
            steps -= 1.0;
        }
        if ui.memory(|memory| memory.has_focus(id)) {
            for (key, by) in [
                (Key::ArrowUp, 1.0),
                (Key::ArrowDown, -1.0),
                (Key::PageUp, LARGE_STEPS),
                (Key::PageDown, -LARGE_STEPS),
            ] {
                if keys::take(ui, key) {
                    steps += by;
                }
            }
        }
        if steps == 0.0 {
            return None;
        }
        let is_shown = value.is_some_and(|value| self.text.write(value) == typed);
        let typed = if is_shown {
            None
        } else {
            self.text.read(typed)
        };
        let from = typed.or(value).unwrap_or_default();
        let stepped = from + steps * self.step;
        Some(stepped.clamp(*self.range.start(), *self.range.end()))
    }

    /// Tells assistive technology the number behind the text.
    fn expose(&self, ui: &Ui, id: Id, value: Option<f64>) {
        ui.accesskit_node_builder(id, |node| {
            node.set_role(Role::SpinButton);
            match value {
                Some(value) => {
                    node.set_numeric_value(value);
                    let text = format!("{} {}", self.text.write(value), self.text.unit());
                    node.set_value(text.trim_end());
                }
                None => node.set_value(self.messages.no_value),
            }
            if *self.range.start() > f64::MIN {
                node.set_min_numeric_value(*self.range.start());
            }
            if *self.range.end() < f64::MAX {
                node.set_max_numeric_value(*self.range.end());
            }
            if self.access == FieldAccess::Editable && ui.is_enabled() {
                node.set_numeric_value_step(self.step);
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
            }
        });
    }
}

#[cfg(test)]
mod tests;
