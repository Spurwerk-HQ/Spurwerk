// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The drop-down list (design system 11 §5).

use std::borrow::Cow;

use eframe::egui::AsIdSalt;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Response;
use eframe::egui::ScrollArea;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::HasPopup;
use eframe::egui::accesskit::Role;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use flieder_egui::inputs::Bridge;
use flieder_egui::inputs::Choice;
use flieder_egui::inputs::Choices;
use spwk_ports_platform::api::Availability;
use spwk_theme::api::LengthToken;

use crate::container::Container;
use crate::field;
use crate::field::FieldLabel;
use crate::field::LabelPlace;
use crate::floating_list;
use crate::floating_list::PressedOutside;
use crate::floating_list::Row;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::platform::Platform;
use crate::popup;
use crate::state;
use crate::text;
use crate::type_ahead::TypeAhead;

const MAX_ROWS: u8 = 12;

/// One choice among many under a label.
#[derive(Clone, Copy, Debug)]
#[must_use = "a drop-down list does nothing until it is shown"]
pub struct DropDown<'a> {
    key: IdSalt,
    label: FieldLabel<'a>,
    options: &'a [&'a str],
    hint: Option<&'a str>,
    no_choice: &'a str,
}

/// The state of the list while it is open.
#[derive(Clone)]
struct OpenList {
    focused: usize,
    typed: TypeAhead,
}

/// What became of an open list in this pass.
enum Outcome {
    Open(OpenList),
    Closed,
    Chosen(usize),
}

impl<'a> DropDown<'a> {
    /// A list of `options` with a key that is unique among the elements beside it and the same in
    /// every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, options: &'a [&'a str]) -> Self {
        Self {
            key: IdSalt::new(key),
            label: FieldLabel::above(label),
            options,
            hint: None,
            no_choice: "",
        }
    }

    /// Sets where the label stands.
    pub const fn label_place(mut self, place: LabelPlace) -> Self {
        self.label.place = place;
        self
    }

    /// Sets what the field shows for a selection that is none of the options, such as "Mixed".
    pub const fn no_choice(mut self, no_choice: &'a str) -> Self {
        self.no_choice = no_choice;
        self
    }

    /// Sets a text below the field that describes it.
    pub const fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Adds the field to `ui` over its whole width, showing the option at `selected`.
    ///
    /// Returns the index of another option once the user chooses it.
    pub fn show(self, ui: &mut Ui, kit: &Kit, selected: usize) -> Option<usize> {
        let id = ui.make_persistent_id(self.key);
        if kit.uses_standard_inputs()
            && self.label.place == LabelPlace::Above
            && self.no_choice.is_empty()
        {
            let choices: Vec<_> = self
                .options
                .iter()
                .enumerate()
                .map(|(index, label)| Choice::new(index, label))
                .collect();
            let bridge = match kit.platform() {
                Platform::Linux => Bridge::AtSpi,
                Platform::Windows | Platform::MacOs => Bridge::Native,
            };
            let was_open = eframe::egui::Popup::is_any_open(ui.ctx());
            let choice = Choices::new(id, self.label.text, &choices)
                .bridge(bridge)
                .with_hint(self.hint)
                .combo(ui, selected);
            focus::reveal_field(ui, id);
            if choice.is_some() || was_open != eframe::egui::Popup::is_any_open(ui.ctx()) {
                keys::take_activation(ui);
            }
            return choice.filter(|choice| *choice != selected);
        }
        self.label.show(ui, kit, id, |ui, label_id| {
            let choice = self.options.get(selected).copied();
            let choice = choice.unwrap_or(self.no_choice);
            let field = choice_field(ui, kit, id, choice);
            let entry = if selected < self.options.len() {
                selected
            } else {
                0
            };
            let list = opened(ui, &field, state::take(ui, id), entry);
            let outcome = list.map_or(Outcome::Closed, |list| {
                self.list(ui, kit, &field, list, selected)
            });
            let (kept, chosen) = match outcome {
                Outcome::Open(list) => (Some(list), None),
                Outcome::Closed => (None, None),
                Outcome::Chosen(index) => (None, Some(index)),
            };
            expose(ui, kit, &field, choice, kept.is_some());
            ui.accesskit_node_builder(id, |node| {
                node.push_labelled_by(label_id.accesskit_id());
            });
            field::explain(ui, kit, id, None, self.hint);
            if let Some(list) = kept {
                state::keep(ui, id, list);
            }
            chosen.filter(|index| *index != selected)
        })
    }

    fn list(
        &self,
        ui: &Ui,
        kit: &Kit,
        field: &Response,
        mut list: OpenList,
        selected: usize,
    ) -> Outcome {
        if keys::take_cancel(ui, kit) || keys::take(ui, Key::Tab) {
            focus::move_to(ui, field.id);
            return Outcome::Closed;
        }
        if keys::take(ui, Key::Enter) {
            focus::move_to(ui, field.id);
            return Outcome::Chosen(list.focused);
        }
        list.follow_keys(ui, self.options);

        let place = Container {
            id: field.id,
            role: Role::ListBox,
            name: self.label.text,
        };
        let shown = floating_list::show(ui, kit, field, place, |ui| {
            self.rows(ui, kit, field, &list, selected)
        });
        match shown {
            Some((Some(index), _)) => {
                focus::move_to(ui, field.id);
                Outcome::Chosen(index)
            }
            Some((None, PressedOutside(true))) => Outcome::Closed,
            Some((None, PressedOutside(false))) | None => Outcome::Open(list),
        }
    }

    /// Draws the options and returns the one that was clicked.
    fn rows(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        field: &Response,
        list: &OpenList,
        selected: usize,
    ) -> Option<usize> {
        let options = self.options.iter().enumerate();
        let rows: Vec<Row<'_>> = options
            .map(|(index, label)| Row {
                id: field.id.with(("option", index)),
                role: Role::ListBoxOption,
                label,
                mark: (index == selected).then_some(Mark::Check),
                shortcut: None,
                availability: Availability::Available,
                obstacle: None,
            })
            .collect();
        let width = rows
            .iter()
            .map(|row| row.width(ui, kit))
            .fold(floating_list::row_width(kit, field), f32::max);
        let focused = rows.get(list.focused).map(|row| row.id);
        let moved = !ui.is_sizing_pass() && focus::focused(ui) != focused;
        if let Some(id) = focused {
            if moved {
                focus::move_to(ui, id);
            }
            focus::hold(ui, id, focus::ALL_KEYS);
        }

        let gap = kit.length(LengthToken::Space2);
        let height = f32::from(MAX_ROWS) * (kit.length(LengthToken::SizeRowDense) + gap) - gap;
        ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| {
                let mut responses = Vec::with_capacity(rows.len());
                for (index, row) in rows.iter().enumerate() {
                    let is_focused = index == list.focused;
                    let sense = if is_focused {
                        Sense::click()
                    } else {
                        Sense::click() - Sense::FOCUSABLE
                    };
                    let response = row.show(ui, kit, width, sense);
                    ui.accesskit_node_builder(row.id, |node| node.set_selected(is_focused));
                    if is_focused && moved {
                        response.scroll_to_me(None);
                    }
                    responses.push(response);
                }
                floating_list::paint_focus(ui, kit, &responses);
                responses.iter().position(Response::clicked)
            })
            .inner
    }
}

impl OpenList {
    fn new(focused: usize) -> Self {
        Self {
            focused,
            typed: TypeAhead::default(),
        }
    }

    /// Moves to the option that the keys pressed in this pass lead to.
    fn follow_keys(&mut self, ui: &Ui, options: &[&str]) {
        let last = options.len().saturating_sub(1);
        if keys::take(ui, Key::ArrowDown) {
            self.focused = last.min(self.focused + 1);
        }
        if keys::take(ui, Key::ArrowUp) {
            self.focused = self.focused.saturating_sub(1);
        }
        if keys::take(ui, Key::Home) {
            self.focused = 0;
        }
        if keys::take(ui, Key::End) {
            self.focused = last;
        }
        keys::take(ui, Key::Space);

        let label = |index: usize| Cow::from(options.get(index).copied().unwrap_or_default());
        let found = self.typed.follow(ui, self.focused, options.len(), label);
        self.focused = found.unwrap_or(self.focused);
    }
}

/// The list after a click on the field or a key that opens it.
fn opened(ui: &Ui, field: &Response, list: Option<OpenList>, selected: usize) -> Option<OpenList> {
    if popup::is_toggled(ui, field, list.is_some()) {
        keys::take_activation(ui);
        field.request_focus();
        return match list {
            Some(_) => None,
            None => Some(OpenList::new(selected)),
        };
    }

    let opens = field.has_focus() && keys::take_with(ui, Modifiers::ALT, Key::ArrowDown);
    list.or_else(|| opens.then(|| OpenList::new(selected)))
}

fn choice_field(ui: &mut Ui, kit: &Kit, id: Id, choice: &str) -> Response {
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let space = kit.length(LengthToken::SizeIconSmall) + kit.length(LengthToken::Space1);
    let width = ui.available_width() - 2.0 * kit.inset() - space;
    let choice = text::wrapped(ui, choice, layout.font, width);
    let height = layout
        .minimum
        .y
        .max(choice.size().y + 2.0 * ui.spacing().button_padding.y);
    let field = field::field_box(ui, kit, id, None, height);
    let mut chevron = field.place;
    chevron.min.x = chevron.max.x - kit.length(LengthToken::SizeIconSmall);
    mark::paint(ui.painter(), kit, chevron, Mark::Expand, field.colour);
    let mut place = field.place;
    place.max.x = chevron.min.x - kit.length(LengthToken::Space1);
    text::paint_line(ui, place, choice, field.colour);
    field.response
}
/// Describes the field to assistive technology.
fn expose(ui: &mut Ui, kit: &Kit, field: &Response, choice: &str, is_open: bool) {
    let enabled = field.enabled();
    field.widget_info(|| WidgetInfo::labeled(Role::ComboBox, enabled, ""));
    ui.accesskit_node_builder(field.id, |node| {
        node.set_value(choice);
    });
    popup::expose(ui, field, HasPopup::Listbox, is_open);
    if kit.platform() == Platform::Linux && !is_open {
        expose_choice(ui, field, choice);
    }
}

/// Holds the choice in a child of its own, since AT-SPI gets no value of a combo box.
///
/// The child has another id for each choice, so that a new choice is announced.
fn expose_choice(ui: &mut Ui, field: &Response, choice: &str) {
    let holder = UiBuilder::new()
        .id_salt("choice")
        .max_rect(field.rect)
        .accessibility_parent(field.id);
    let child = ui.new_child(holder);
    let id = field.id.with(("choice", choice));
    let response = child.interact(field.rect, id, Sense::hover());
    let enabled = field.enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::MenuListOption, enabled, choice));
    child.accesskit_node_builder(id, |node| node.set_selected(true));
}

#[cfg(test)]
mod tests;
