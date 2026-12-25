// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menu for what lies under the pointer or has the focus (design system 10 §5).

use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Ui;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::Role;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Menu;

use crate::container::Container;
use crate::floating_list;
use crate::floating_list::PressedOutside;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::menu_list::MenuList;
use crate::state;

#[cfg(test)]
mod tests;

/// Where the user asked for a context menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuPlace {
    /// The element that gets the focus back.
    owner: Id,
    rect: Rect,
    way: AskedBy,
}

/// How the user asked for the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AskedBy {
    Pointer,
    /// The first item takes the focus.
    Keyboard,
}

impl MenuPlace {
    /// Where the user asks `owner` for its context menu in this pass: at the pointer, or with the
    /// keyboard or assistive technology at `focused`, the place of what has the focus in it.
    #[must_use]
    pub fn asked(ui: &Ui, owner: &Response, focused: Option<Rect>) -> Option<Self> {
        ui.accesskit_node_builder(owner.id, |node| node.add_action(Action::ShowContextMenu));
        if owner.secondary_clicked() {
            let at = owner.interact_pointer_pos().or(owner.hover_pos())?;
            return Some(Self {
                owner: owner.id,
                rect: Rect::from_pos(at),
                way: AskedBy::Pointer,
            });
        }
        let by_key = owner.has_focus()
            && (keys::take(ui, Key::Menu) || keys::take_with(ui, Modifiers::SHIFT, Key::F10));
        let is_requested =
            ui.input(|input| input.has_accesskit_action_request(owner.id, Action::ShowContextMenu));
        (by_key || is_requested).then(|| {
            let seen = focused.map(|place| place.intersect(owner.rect));
            let seen = seen.filter(Rect::is_positive);
            Self {
                owner: owner.id,
                rect: seen.unwrap_or(Rect::from_pos(owner.rect.center())),
                way: AskedBy::Keyboard,
            }
        })
    }

    /// The point of the pointer, unless the user asked without it.
    #[must_use]
    pub fn pointed(&self) -> Option<Pos2> {
        (self.way == AskedBy::Pointer).then_some(self.rect.min)
    }
}

/// What the user did with a context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuOutcome {
    /// It stays open.
    Open,
    /// It closes without a choice.
    Closed,
    /// It closes with this command.
    Chosen(CommandId),
}

/// A menu that is open at a place, shown in every pass until it closes.
#[derive(Clone, Copy, Debug)]
#[must_use = "a context menu does nothing until it is shown"]
pub struct ContextMenu<'a> {
    place: MenuPlace,
    menu: &'a Menu,
}

/// The current item; none after the pointer opened the menu.
#[derive(Clone, Copy)]
struct Current(Option<usize>);

impl<'a> ContextMenu<'a> {
    /// The menu that was asked for at `place`; its title is its name.
    pub const fn new(place: MenuPlace, menu: &'a Menu) -> Self {
        Self { place, menu }
    }

    /// Shows the menu above everything else in the window of `ui`.
    #[must_use]
    pub fn show(self, ui: &Ui, kit: &Kit) -> MenuOutcome {
        let owner = self.place.owner;
        let list = MenuList {
            id: owner.with("context-menu"),
            menu: self.menu,
        };
        let current = state::take(ui, list.id);
        let first = (self.place.way == AskedBy::Keyboard).then_some(0);
        let Current(item) = current.unwrap_or(Current(first));
        if keys::take_cancel(ui, kit) || keys::take(ui, Key::Tab) {
            focus::move_to(ui, owner);
            return MenuOutcome::Closed;
        }
        let item = list.follow_keys(ui, item);
        if item.is_none() {
            focus::hold(ui, owner, focus::ALL_KEYS);
        }
        let holder = Container {
            id: list.id,
            role: Role::Menu,
            name: &self.menu.title,
        };
        let rows = |ui: &mut Ui| list.show(ui, kit, item);
        let shown = floating_list::show_at(ui, kit, self.place.rect, holder, rows);
        match shown {
            Some((Some(command), _)) => {
                focus::move_to(ui, owner);
                MenuOutcome::Chosen(command)
            }
            Some((None, PressedOutside(true))) => MenuOutcome::Closed,
            Some((None, PressedOutside(false))) | None => {
                state::keep(ui, list.id, Current(item));
                MenuOutcome::Open
            }
        }
    }
}
