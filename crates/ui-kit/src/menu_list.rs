// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The items of one open menu (design system 10 §4).

use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use eframe::egui::vec2;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::floating_list;
use crate::floating_list::Row;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::mark::Mark;

/// An open menu.
#[derive(Clone, Copy)]
pub(crate) struct MenuList<'a> {
    pub(crate) id: Id,
    pub(crate) menu: &'a Menu,
}

/// The items of `menu` without its separators.
pub(crate) fn items(menu: &Menu) -> impl Iterator<Item = &MenuItem> {
    menu.entries.iter().filter_map(|entry| {
        if let MenuEntry::Item(item) = entry {
            Some(item)
        } else {
            None
        }
    })
}

impl MenuList<'_> {
    /// The current item after the arrow keys pressed in this pass, by its place among the items.
    pub(crate) fn follow_keys(&self, ui: &Ui, item: Option<usize>) -> Option<usize> {
        let count = items(self.menu).count();
        let last = count.checked_sub(1)?;
        let mut current = item;
        if keys::take(ui, Key::ArrowDown) {
            current = Some(current.map_or(0, |item| (item + 1) % count));
        }
        if keys::take(ui, Key::ArrowUp) {
            current = Some(current.map_or(last, |item| (item + last) % count));
        }
        if keys::take(ui, Key::Home) {
            current = Some(0);
        }
        if keys::take(ui, Key::End) {
            current = Some(last);
        }
        current
    }

    /// Draws the menu with the focus on `item` and returns the command that was chosen.
    pub(crate) fn show(self, ui: &mut Ui, kit: &Kit, item: Option<usize>) -> Option<CommandId> {
        let focused = item.map(|item| self.item_id(item));
        let moved = !ui.is_sizing_pass() && focus::focused(ui) != focused;
        if let Some(id) = focused {
            if moved {
                focus::move_to(ui, id);
            }
            focus::hold(ui, id, focus::ALL_KEYS);
        }

        let rows = items(self.menu)
            .enumerate()
            .map(|(place, item)| row(self.item_id(place), item));
        let width = rows
            .map(|row| row.width(ui, kit))
            .fold(kit.length(LengthToken::SizeControl), f32::max);
        let chosen = floating_list::scrolled(ui, kit, |ui| {
            let mut responses = Vec::new();
            let mut chosen = None;
            for entry in &self.menu.entries {
                let item = match entry {
                    MenuEntry::Item(item) => item,
                    MenuEntry::Separator => {
                        separator(ui, kit, width);
                        continue;
                    }
                    MenuEntry::Platform(_) | _ => continue,
                };
                let id = self.item_id(responses.len());
                let is_focused = focused == Some(id);
                let response = show_item(ui, kit, id, item, (width, is_focused));
                if response.clicked() && item.availability == Availability::Available {
                    chosen = Some(item.command);
                }
                if is_focused && moved {
                    response.scroll_to_me(None);
                }
                responses.push(response);
            }
            floating_list::paint_focus(ui, kit, &responses);
            chosen
        });
        keys::take_activation(ui);
        chosen
    }

    fn item_id(&self, item: usize) -> Id {
        self.id.with(("item", item))
    }
}

fn row(id: Id, item: &MenuItem) -> Row<'_> {
    let (role, mark) = match item.mark {
        ItemMark::None => (Role::MenuItem, None),
        ItemMark::Check(marked) => (
            Role::MenuItemCheckBox,
            (marked == Marked::Yes).then_some(Mark::Check),
        ),
        ItemMark::Radio(marked) => (
            Role::MenuItemRadio,
            (marked == Marked::Yes).then_some(Mark::Radio),
        ),
    };
    Row {
        id,
        role,
        label: &item.label,
        mark,
        shortcut: item.shortcut.as_ref().map(|keys| keys.text.as_str()),
        availability: item.availability,
        obstacle: item.obstacle.as_deref(),
    }
}

fn show_item(
    ui: &mut Ui,
    kit: &Kit,
    id: Id,
    item: &MenuItem,
    (width, is_focused): (f32, bool),
) -> Response {
    let sense = if is_focused {
        Sense::click()
    } else {
        Sense::click() - Sense::FOCUSABLE
    };
    let response = row(id, item).show(ui, kit, width, sense);
    if let ItemMark::Check(marked) | ItemMark::Radio(marked) = item.mark {
        let toggled = match marked {
            Marked::Yes => Toggled::True,
            Marked::No => Toggled::False,
        };
        ui.accesskit_node_builder(id, |node| node.set_toggled(toggled));
    }
    response
}

fn separator(ui: &mut Ui, kit: &Kit, width: f32) {
    let gap = kit.length(LengthToken::Space1);
    let stroke = kit.stroke(LengthToken::StrokeHairline, ColourToken::BorderHairline);
    let (_, rect) = ui.allocate_space(vec2(width, 2.0 * gap + stroke.width));
    ui.painter().hline(rect.x_range(), rect.center().y, stroke);
}
