// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The search field that filters a list (design system 11 §7).

use std::time::Duration;

use eframe::egui::AsIdSalt;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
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
use crate::text_field::FieldAccess;
use crate::text_line::TextLine;

/// The seconds without typing after which the number of results is told.
const PAUSE: f64 = 0.5;

/// What the user wants with the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchRequest {
    /// Filters by this text, which is empty to show everything.
    Filter(String),
    /// Goes on in the results.
    EnterResults,
}

/// A line of text that filters a list at every letter.
#[derive(Clone, Copy, Debug)]
#[must_use = "a field does nothing until it is shown"]
pub struct SearchField<'a> {
    key: IdSalt,
    name: &'a str,
    clear: &'a str,
}

/// The number of results as it was told last.
#[derive(Clone)]
struct Told {
    results: String,
    typed_at: f64,
}

impl<'a> SearchField<'a> {
    /// A field with a key that is unique among the elements beside it, its name, which also shows
    /// while it is empty, and the name of the button that clears it.
    pub fn new(key: impl AsIdSalt, name: &'a str, clear: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            name,
            clear,
        }
    }

    /// Adds the field with `filter` to `ui` over its whole width, and `results`, which says how
    /// many there are, below it.
    pub fn show(
        self,
        ui: &mut Ui,
        kit: &Kit,
        filter: &str,
        results: &str,
    ) -> Option<SearchRequest> {
        let id = ui.make_persistent_id(self.key);
        ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
        let mut typed = filter.to_owned();
        let mut enters_results = false;
        if ui.memory(|memory| memory.has_focus(id)) {
            if keys::take_cancel(ui, kit) {
                if typed.is_empty() {
                    ui.memory_mut(|memory| memory.surrender_focus(id));
                }
                typed.clear();
            }
            enters_results = keys::take(ui, Key::ArrowDown);
        }
        let button = if filter.is_empty() {
            0.0
        } else {
            kit.length(LengthToken::SizeControl)
        };
        let line = TextLine {
            access: FieldAccess::Editable,
            error: None,
            font: TextToken::Body,
            unit: None,
            placeholder: self.name,
            mark: Some(Mark::Search),
            space_at_end: button,
        };
        let response = line.show(ui, kit, id, &mut typed);
        ui.accesskit_node_builder(id, |node| {
            node.set_role(Role::SearchInput);
            node.set_label(self.name);
        });
        if button > 0.0 && self.clear_button(ui, kit, response.rect, id) {
            typed.clear();
            focus::move_to(ui, id);
        }
        let is_changed = typed != filter;
        tell_results(ui, kit, id, is_changed, results);
        if is_changed {
            ui.request_repaint();
            Some(SearchRequest::Filter(typed))
        } else {
            enters_results.then_some(SearchRequest::EnterResults)
        }
    }

    /// Shows the button at the end of the line `field`; returns whether it was pressed.
    fn clear_button(self, ui: &mut Ui, kit: &Kit, field: Rect, id: Id) -> bool {
        let place = field.with_min_x(field.max.x - field.height());
        let response = ui.interact(place, id.with("clear"), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, self.clear));
        let colour = kit.colour(ColourToken::FieldText);
        mark::paint(ui.painter(), kit, place, Mark::Close, colour);
        if response.has_focus() && focus::is_visible(ui) {
            focus::paint_ring(ui, kit, place);
        }
        let is_pressed = response.clicked();
        response.on_hover_text(self.clear);
        is_pressed
    }
}

/// Says how many results there are, once typing pauses.
fn tell_results(ui: &mut Ui, kit: &Kit, field: Id, is_typing: bool, results: &str) {
    let id = field.with("results");
    let now = ui.input(|input| input.time);
    let mut told = state::take(ui, id).unwrap_or_else(|| Told {
        results: results.to_owned(),
        typed_at: now - PAUSE,
    });
    if is_typing {
        told.typed_at = now;
    }
    if told.results != results {
        let left = told.typed_at + PAUSE - now;
        if left > 0.0 {
            ui.request_repaint_after(Duration::try_from_secs_f64(left).unwrap_or_default());
        } else {
            results.clone_into(&mut told.results);
        }
    }
    let style = (TextToken::Caption, ColourToken::FieldHint);
    text::paragraph(ui, kit, id.with("text"), &told.results, style);
    ui.accesskit_node_builder(id.with("text"), |node| node.set_live(Live::Polite));
    state::keep(ui, id, told);
}
#[cfg(test)]
mod tests;
