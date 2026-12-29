// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menu bar in the window, for Windows and Linux (design system 10 §4, ADR-0056).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::navigation::Bar;
use flieder_egui::navigation::Event;
use flieder_egui::navigation::Item;
use flieder_egui::navigation::MenuSpace;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuEntry;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::kit::Kit;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Target {
    Title(usize),
    Command(CommandId),
}

/// Every command of the program, in menus.
#[derive(Clone, Copy, Debug)]
#[must_use = "a menu bar does nothing until it is shown"]
pub struct MenuBar<'a> {
    key: IdSalt,
    label: &'a str,
    menus: &'a [Menu],
}

impl<'a> MenuBar<'a> {
    /// A menu bar called `label`, with a key that is unique among the elements beside it and the
    /// same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, menus: &'a [Menu]) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            menus,
        }
    }

    /// Adds the menu bar to `ui` and returns the command that the user chose.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Option<CommandId> {
        let id = ui.make_persistent_id(self.key);
        let groups: Vec<_> = self.menus.iter().map(commands).collect();
        let titles: Vec<_> = self
            .menus
            .iter()
            .zip(&groups)
            .enumerate()
            .map(|(index, (menu, items))| Item::submenu(Target::Title(index), &menu.title, items))
            .collect();
        let control = kit.length(LengthToken::SizeControl);
        let status = kit.theme().text_style(TextToken::Caption).line_height.get();
        let space = MenuSpace {
            available: ui.available_size(),
            fixed_height: kit.length(LengthToken::SizeSafetyMin)
                + 2.0 * status
                + control
                + 2.0 * kit.length(LengthToken::Space2),
            content_height: control,
        };
        match Bar::new(id, self.label, &titles)
            .focus_disabled()
            .without_pointer_preselection()
            .responsive_menu_bar(ui, space)
        {
            Some(Event::Activate(Target::Command(command))) => Some(command),
            _ => None,
        }
    }
}

fn commands(menu: &Menu) -> Vec<Item<'_, Target>> {
    let mut group = false;
    let mut commands = Vec::new();
    for entry in &menu.entries {
        let item = match entry {
            MenuEntry::Item(item) => item,
            MenuEntry::Separator => {
                group = !commands.is_empty();
                continue;
            }
            MenuEntry::Platform(_) | _ => continue,
        };
        let key = Target::Command(item.command);
        let mut action = match item.mark {
            ItemMark::None => Item::command(key, &item.label),
            ItemMark::Check(mark) => Item::check(key, &item.label, mark == Marked::Yes),
            ItemMark::Radio(mark) => Item::radio(key, &item.label, mark == Marked::Yes),
        };
        if let Some(shortcut) = &item.shortcut {
            action = action.shortcut(&shortcut.text);
        }
        if item.availability == Availability::Unavailable {
            action = action.disabled();
        }
        if group {
            action = action.group_start();
            group = false;
        }
        commands.push(action);
    }
    commands
}

#[cfg(test)]
mod tests;
