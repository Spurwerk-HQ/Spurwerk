// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The search field that filters a list (design system 11 §7).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::Field;
use flieder_egui::SearchEvent;

use crate::focus;
use crate::kit::Kit;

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

impl<'a> SearchField<'a> {
    /// A field with a key that is unique among the elements beside it, its visible name
    /// and the name of the button that clears it.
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
        kit.input(ui, |ui| {
            let mut query = filter.to_owned();
            let event = Field::search_response(ui, id, self.name, &mut query, self.clear, results);
            focus::reveal_input(ui, &event.response);
            match event.inner? {
                SearchEvent::Changed => Some(SearchRequest::Filter(query)),
                SearchEvent::EnterResults => Some(SearchRequest::EnterResults),
                SearchEvent::Left | _ => None,
            }
        })
    }
}

#[cfg(test)]
mod tests;
