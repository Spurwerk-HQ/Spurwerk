// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menu bar in the window, for Windows and Linux (design system 10 §4, ADR-0056).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::HasPopup;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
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
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::container::Container;
use crate::focus;
use crate::hover;
use crate::kit::Kit;
use crate::popup;
use crate::text;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Target {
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
    explain: &'a str,
    dismiss: &'a str,
}

impl<'a> MenuBar<'a> {
    /// A menu bar called `label`, with a key that is unique among the elements beside it and the
    /// same in every frame.
    pub fn new(
        key: impl AsIdSalt,
        label: &'a str,
        menus: &'a [Menu],
        explain: &'a str,
        dismiss: &'a str,
    ) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            menus,
            explain,
            dismiss,
        }
    }

    /// Adds the menu bar to `ui` and returns the command that the user chose.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Option<CommandId> {
        let id = ui.make_persistent_id(self.key);
        if kit.pose().is_some() {
            self.preview(ui, kit, id);
            return None;
        }
        let groups: Vec<_> = self.menus.iter().map(commands).collect();
        let titles: Vec<_> = self
            .menus
            .iter()
            .zip(&groups)
            .enumerate()
            .map(|(index, (menu, items))| Item::submenu(Target::Title(index), &menu.title, items))
            .collect();
        let control = kit.length(LengthToken::SizeControl);
        let space = MenuSpace {
            available: ui.available_size(),
            // Workspace tabs and the panel header each need a row and a gap.
            fixed_height: 2.0 * (control + ui.spacing().item_spacing.y),
            content_height: control,
        };
        match Bar::new(id, self.label, &titles)
            .reason_actions(self.explain, self.dismiss)
            .focus_disabled()
            .without_pointer_preselection()
            .responsive_menu_bar(ui, space)
        {
            Some(Event::Activate(Target::Command(command))) => Some(command),
            _ => None,
        }
    }

    fn preview(self, ui: &mut Ui, kit: &Kit, id: eframe::egui::Id) {
        let bar = Container {
            id,
            role: Role::MenuBar,
            name: self.label,
        };
        bar.show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (index, menu) in self.menus.iter().enumerate() {
                    preview_title(ui, kit, id.with(index), &menu.title);
                }
            });
        });
    }
}

pub(crate) fn commands(menu: &Menu) -> Vec<Item<'_, Target>> {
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
            action = match item.obstacle.as_deref() {
                Some(reason) => action.disabled_with_tooltip(reason),
                None => action.disabled(),
            };
        }
        if group {
            action = action.group_start();
            group = false;
        }
        commands.push(action);
    }
    commands
}

fn preview_title(ui: &mut Ui, kit: &Kit, id: eframe::egui::Id, name: &str) {
    let padding = kit.inset();
    let layout = ControlLayout::new(ui, ControlRole::Toolbar);
    let font = layout.font.clone();
    let label = text::line(ui, name, font, f32::INFINITY);
    let height = kit.length(LengthToken::SizeRowDense).max(layout.minimum.y);
    let width = (label.size().x + 2.0 * padding).max(kit.length(LengthToken::SizeTargetMin));
    let (_, rect) = ui.allocate_space(vec2(width, height));
    let sense = Sense::click() - Sense::FOCUSABLE;
    let response = ui.interact(rect, id, sense);
    let rect = layout.surface(rect);
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, ui.is_enabled(), name));
    popup::expose(ui, &response, HasPopup::Menu, false);
    if kit.shows_hover(&response) || kit.shows_press(&response) {
        let fill = kit.colour(ColourToken::MenuItemFillHover);
        ui.painter().rect_filled(rect, 0.0, fill);
        hover::paint_outline(ui, kit, rect);
    }
    let place = rect.shrink2(vec2(padding, 0.0));
    text::paint_line(ui, place, label, kit.colour(ColourToken::TextPrimary));
    if kit.shows_focus(ui, &response) {
        focus::paint_ring(ui, kit, rect);
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use tests::file_menu;
