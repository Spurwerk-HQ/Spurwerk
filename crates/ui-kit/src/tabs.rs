// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tabs (design system 12 §2).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::accesskit::Role;
use flieder_egui::design::metrics;
use flieder_egui::icons::Icon;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::workspace;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MIN_PANEL_LENGTH;
use spwk_theme::api::TextToken;
use spwk_theme::api::WORKSPACE_SUMMARY_MIN;

use crate::container::Container;
use crate::kit::Kit;
use crate::tab_strip;
use crate::tab_strip::Tab;
use crate::tab_strip::TabPointer;
use crate::tab_strip::TabStrip;

/// Switches between views of the same level.
#[derive(Clone, Copy, Debug)]
#[must_use = "tabs do nothing until they are shown"]
pub struct Tabs<'a> {
    workspace: Option<(&'a [Icon], &'a str)>,
    key: IdSalt,
    label: &'a str,
    names: &'a [&'a str],
}

impl<'a> Tabs<'a> {
    /// Tabs called `names`, `label` as a whole, with a key that is unique among the
    /// elements beside them and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, names: &'a [&'a str]) -> Self {
        Self {
            workspace: None,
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
            let label = tab_strip::label_width(ui, kit, TextToken::Body, name);
            width + (label + 2.0 * padding).min(available).max(target) + gap
        })
    }

    /// Uses the top-level navigation marker for the application workspaces.
    pub const fn workspace(mut self, icons: &'a [Icon], title: &'a str) -> Self {
        self.workspace = Some((icons, title));
        self
    }

    fn item(&self, index: usize, name: &'a str) -> Item<'a, usize> {
        let tab = Item::tab(index, name);
        match self.workspace.and_then(|(icons, _)| icons.get(index)) {
            Some(icon) => tab.icon(*icon),
            None => tab,
        }
    }

    fn navigation(
        &self,
        ui: &mut Ui,
        bar: Bar<'_, usize>,
        selected: usize,
        reserved: f32,
    ) -> Option<Event<usize>> {
        let Some((_, title)) = self.workspace else {
            return bar.panel_tabs(ui, selected);
        };
        let font = flieder_egui::typography::semibold(ui.style());
        let title_width = crate::text::line(ui, title, font, f32::INFINITY).size().x;
        let gap = ui.spacing().item_spacing;
        let edge = f32::from(metrics::PANEL_INSET);
        let need = title_width.max(WORKSPACE_SUMMARY_MIN.get()) + reserved + gap.x + 2.0 * edge;
        if !title.is_empty()
            && need <= ui.available_width()
            && ui.available_height()
                >= ui.spacing().interact_size.y + edge + gap.y + MIN_PANEL_LENGTH.get()
        {
            workspace::header(ui, title, "", "", reserved, |ui| bar.tabs(ui, selected))
        } else {
            bar.tabs(ui, selected)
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
        let items: Vec<_> = self
            .names
            .iter()
            .enumerate()
            .map(|(index, name)| self.item(index, name))
            .collect();
        let bar = Bar::new(id, self.label, &items);
        let reserved = bar.tabs_width(ui, selected);
        if let Some(name) = self.names.get(selected)
            && reserved <= ui.available_width()
        {
            let draw = |ui: &mut Ui| self.navigation(ui, bar, selected, reserved);
            let event = if kit.theme().brand_mode().is_none()
                && let Some(view) = crate::style::view(kit)
            {
                view.scope(ui, id.with("appearance"), draw).inner
            } else {
                draw(ui)
            };
            Container {
                id: id.with(("tab", selected)).with("content"),
                role: Role::TabPanel,
                name,
            }
            .show(ui, |ui| panel(ui, selected));
            return match event {
                Some(Event::Select(index)) if index != selected => Some(index),
                _ => None,
            };
        }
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
            Container {
                id: tab.id.with("content"),
                role: Role::TabPanel,
                name: tab.name,
            }
            .show(ui, |ui| panel(ui, input.current));
        }
        let selection = input.clicked.unwrap_or(input.current);
        (selection != selected).then_some(selection)
    }
}

#[cfg(test)]
mod tests;
