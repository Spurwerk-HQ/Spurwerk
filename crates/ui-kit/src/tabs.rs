// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tabs (design system 12 §2).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::accesskit::Role;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::kit::Kit;
use crate::tab_strip::Tab;
use crate::tab_strip::TabPointer;
use crate::tab_strip::TabStrip;
use crate::text;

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

    /// Leaves the full name of each tab in reach when system text grows.
    fn row_width(&self, ui: &Ui, kit: &Kit) -> f32 {
        let available = ui.available_width();
        if kit.text_growth() <= 1.0 {
            return available;
        }
        let gap = kit.length(LengthToken::Space2);
        let padding = kit.length(LengthToken::Space3);
        let target = kit.length(LengthToken::SizeTargetMin);
        self.names.iter().fold(-gap, |width, name| {
            let font = kit.font(TextToken::Body);
            let line = text::line(ui, name, font, f32::INFINITY);
            width + (line.size().x + 2.0 * padding).min(available).max(target) + gap
        })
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
        };
        let viewport = ui.available_width();
        let width = self.row_width(ui, kit);
        let input = if width > viewport {
            ScrollArea::horizontal()
                .id_salt(id.with("labels"))
                .min_scrolled_width(kit.length(LengthToken::SizeTargetMin))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(width);
                    strip.show(ui, kit, selected)
                })
                .inner
        } else {
            strip.show(ui, kit, selected)
        };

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
