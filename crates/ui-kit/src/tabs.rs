// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tabs (design system 12 §2).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use eframe::egui::accesskit::Role;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::kit::Kit;
use crate::tab_strip::StripLine;
use crate::tab_strip::Tab;
use crate::tab_strip::TabPointer;
use crate::tab_strip::TabStrip;

/// Switches between views of the same level.
#[derive(Clone, Copy, Debug)]
#[must_use = "tabs do nothing until they are shown"]
pub struct Tabs<'a> {
    key: IdSalt,
    label: &'a str,
    names: &'a [&'a str],
}

impl<'a> Tabs<'a> {
    /// Tabs called `names`, `label` as a whole, with a key that is unique among the
    /// elements beside them and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, names: &'a [&'a str]) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            names,
        }
    }

    /// Adds the tabs to `ui`, and below them the panel of the selected one, which `panel` draws.
    ///
    /// Returns the index of another tab once the user selects it. `panel` gets the index of the
    /// tab whose panel it draws.
    pub fn show(
        self,
        ui: &mut Ui,
        kit: &Kit,
        selected: usize,
        panel: impl FnOnce(&mut Ui, usize),
    ) -> Option<usize> {
        let id = ui.make_persistent_id(self.key);
        let names = self.names.iter().enumerate();
        let tabs: Vec<_> = names
            .map(|(index, name)| Tab {
                id: id.with(("tab", index)),
                name,
            })
            .collect();
        let strip = TabStrip {
            id,
            label: self.label,
            tabs: &tabs,
            selected_style: TextToken::Body,
            pointer: TabPointer::Click,
            line: StripLine::Row,
        };
        let input = strip.show(ui, kit, selected);

        if let Some(tab) = tabs.get(input.current) {
            let place = Container {
                id: tab.id,
                role: Role::TabPanel,
                name: tab.name,
            };
            place.show(ui, |ui| panel(ui, input.current));
        }
        let selection = input.clicked.unwrap_or(input.current);
        (selection != selected).then_some(selection)
    }
}

#[cfg(test)]
mod tests;
