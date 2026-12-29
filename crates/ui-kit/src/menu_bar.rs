// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menu bar in the window, for Windows and Linux (design system 10 §4, ADR-0056).

use eframe::egui::AsIdSalt;
use eframe::egui::Event;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::HasPopup;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Menu;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::container::Container;
use crate::floating_list;
use crate::floating_list::PressedOutside;
use crate::focus;
use crate::hover;
use crate::keys;
use crate::kit::Kit;
use crate::menu_list;
use crate::menu_list::MenuList;
use crate::popup;
use crate::state;
use crate::text;

/// Every command of the program, in menus.
#[derive(Clone, Copy, Debug)]
#[must_use = "a menu bar does nothing until it is shown"]
pub struct MenuBar<'a> {
    key: IdSalt,
    label: &'a str,
    menus: &'a [Menu],
}

/// What the menu bar remembers.
#[derive(Clone, Copy, Default)]
struct Memory {
    alt: AltKey,
    /// The title that is current, while the keyboard or the pointer is in the menu bar.
    active: Option<Active>,
}

#[derive(Clone, Copy)]
struct Active {
    title: usize,
    /// The open menu's current item, or `None` while no menu is open.
    list: Option<OpenMenu>,
    /// What had the focus before.
    origin: Option<Id>,
}

/// The current item of an open menu, by its place among the items; none after the pointer opened it.
#[derive(Clone, Copy)]
struct OpenMenu {
    item: Option<usize>,
}

/// Follows whether Alt is pressed and released alone, which leads to the menu bar.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum AltKey {
    #[default]
    Idle,
    HeldAlone,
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
        let mut memory: Memory = state::take(ui, id).unwrap_or_default();
        let reachable = ui.memory(|memory| memory.allows_interaction(ui.layer_id()));
        let is_example = kit.pose().is_some();
        let called = !is_example && (memory.alt.follow(ui) || keys::is_pressed(ui, Key::F10));
        if !reachable || self.menus.is_empty() {
            memory.active = None;
        } else if called {
            keys::take(ui, Key::F10);
            memory.active = toggle(ui, memory.active);
        }
        if let Some(active) = memory.active {
            memory.active = self.follow_keys(ui, kit, active);
        }

        let bar = Container {
            id,
            role: Role::MenuBar,
            name: self.label,
        };
        let titles = bar.show(ui, |ui| {
            ui.horizontal_wrapped(|ui| self.titles(ui, kit, id, &mut memory.active))
                .inner
        });
        let chosen = memory
            .active
            .and_then(|active| self.menu(ui, kit, id, &titles, active, &mut memory.active));
        state::keep(ui, id, memory);
        chosen
    }

    /// Moves between the titles, and into and out of their menus.
    fn follow_keys(&self, ui: &Ui, kit: &Kit, mut active: Active) -> Option<Active> {
        if keys::take_cancel(ui, kit) {
            if active.list.take().is_none() {
                focus::return_to_or_drop(ui, active.origin);
                return None;
            }
            return Some(active);
        }
        if keys::take(ui, Key::Tab) || keys::take_with(ui, Modifiers::SHIFT, Key::Tab) {
            focus::return_to_or_drop(ui, active.origin);
            return None;
        }

        let count = self.menus.len();
        let step = if keys::take(ui, Key::ArrowRight) {
            1
        } else if keys::take(ui, Key::ArrowLeft) {
            count - 1
        } else {
            0
        };
        if step != 0 {
            active.title = (active.title + step) % count;
            active.list = active.list.map(|_| OpenMenu { item: Some(0) });
        }

        if active.list.is_none() {
            let last = self.item_count(active.title).saturating_sub(1);
            if keys::take(ui, Key::ArrowDown) || keys::take_activation(ui) {
                active.list = Some(OpenMenu { item: Some(0) });
            } else if keys::take(ui, Key::ArrowUp) {
                active.list = Some(OpenMenu { item: Some(last) });
            }
        }
        Some(active)
    }

    fn item_count(&self, title: usize) -> usize {
        self.menus
            .get(title)
            .map_or(0, |menu| menu_list::items(menu).count())
    }

    /// Draws the titles and follows the pointer on them.
    fn titles(&self, ui: &mut Ui, kit: &Kit, id: Id, active: &mut Option<Active>) -> Vec<Response> {
        ui.spacing_mut().item_spacing = Vec2::splat(kit.length(LengthToken::Space2));
        let before = *active;
        let titles: Vec<Response> = self
            .menus
            .iter()
            .enumerate()
            .map(|(index, menu)| {
                let here = before.filter(|active| active.title == index);
                title(ui, kit, id.with(("title", index)), &menu.title, here)
            })
            .collect();

        for (index, title) in titles.iter().enumerate() {
            let open = before.filter(|active| active.list.is_some());
            let origin = match before {
                Some(active) => active.origin,
                None => focus::focused(ui),
            };
            let opened = Active {
                title: index,
                list: Some(OpenMenu { item: None }),
                origin,
            };
            let closes = open.is_some_and(|active| active.title == index);
            if popup::is_toggled(ui, title, closes) {
                *active = (!closes).then_some(opened);
                if closes {
                    focus::return_to_or_drop(ui, origin);
                }
            } else if title.hovered() && open.is_some_and(|active| active.title != index) {
                *active = Some(opened);
            }
        }

        let focused = titles.iter().find(|title| kit.shows_focus(ui, title));
        if let Some(title) = focused {
            focus::paint_ring(ui, kit, title.rect);
        }
        titles
    }

    /// Shows the open menu and returns the command that was chosen in it.
    fn menu(
        &self,
        ui: &Ui,
        kit: &Kit,
        id: Id,
        titles: &[Response],
        active: Active,
        next: &mut Option<Active>,
    ) -> Option<CommandId> {
        let menu = self.menus.get(active.title)?;
        let anchor = titles.get(active.title)?;
        let Some(open) = active.list else {
            if ui.input(|input| input.pointer.any_pressed()) && !is_pressed(titles) {
                *next = None;
            } else {
                hold_focus(ui, anchor.id);
            }
            return None;
        };

        let list = MenuList {
            id: id.with(("menu", active.title)),
            menu,
        };
        let item = list.follow_keys(ui, open.item);
        if item.is_none() {
            hold_focus(ui, anchor.id);
        }
        let place = Container {
            id: list.id,
            role: Role::Menu,
            name: &menu.title,
        };
        let (chosen, PressedOutside(pressed_outside)) =
            floating_list::show(ui, kit, anchor, place, |ui| list.show(ui, kit, item))?;
        *next = if chosen.is_some() {
            focus::return_to_or_drop(ui, active.origin);
            None
        } else if pressed_outside && !is_pressed(titles) {
            None
        } else {
            Some(Active {
                list: Some(OpenMenu { item }),
                ..active
            })
        };
        chosen
    }
}

/// Whether the pointer is pressed on a title.
fn is_pressed(titles: &[Response]) -> bool {
    titles.iter().any(Response::is_pointer_button_down_on)
}

/// Enters the menu bar at its first title, or leaves it.
fn toggle(ui: &Ui, active: Option<Active>) -> Option<Active> {
    if let Some(active) = active {
        focus::return_to_or_drop(ui, active.origin);
        return None;
    }
    Some(Active {
        title: 0,
        list: None,
        origin: focus::focused(ui),
    })
}

/// Gives the focus to `id` and keeps every key for the menu bar.
fn hold_focus(ui: &Ui, id: Id) {
    if focus::focused(ui) != Some(id) {
        focus::move_to(ui, id);
    }
    focus::hold(ui, id, focus::ALL_KEYS);
}

/// Draws one title; `active` is set for the current one.
fn title(ui: &mut Ui, kit: &Kit, id: Id, name: &str, active: Option<Active>) -> Response {
    let padding = kit.inset();
    let layout = ControlLayout::new(ui, ControlRole::Toolbar);
    let font = layout.font.clone();
    let label = text::line(ui, name, font, f32::INFINITY);
    let height = kit.length(LengthToken::SizeRowDense).max(layout.minimum.y);
    let width = (label.size().x + 2.0 * padding).max(kit.length(LengthToken::SizeTargetMin));
    let (_, rect) = ui.allocate_space(vec2(width, height));
    let is_open = active.is_some_and(|active| active.list.is_some());
    let sense = if active.is_some() {
        Sense::click()
    } else {
        Sense::click() - Sense::FOCUSABLE
    };
    let response = ui.interact(rect, id, sense);
    let rect = layout.surface(rect);
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, ui.is_enabled(), name));
    popup::expose(ui, &response, HasPopup::Menu, is_open);
    if is_open || kit.shows_hover(&response) || response.has_focus() {
        let fill = kit.colour(ColourToken::MenuItemFillHover);
        ui.painter().rect_filled(rect, 0.0, fill);
        hover::paint_outline(ui, kit, rect);
    }
    let place = rect.shrink2(vec2(padding, 0.0));
    text::paint_line(ui, place, label, kit.colour(ColourToken::TextPrimary));
    response
}

impl AltKey {
    /// Follows the keys of this pass and tells whether Alt was just released alone.
    fn follow(&mut self, ui: &Ui) -> bool {
        ui.input(|input| {
            let mut released = false;
            for event in &input.events {
                released |= self.follow_event(event);
            }
            released
        })
    }

    fn follow_event(&mut self, event: &Event) -> bool {
        if let Event::Key {
            key: Key::AltLeft,
            pressed,
            repeat,
            modifiers,
            ..
        } = event
        {
            let others = modifiers.ctrl || modifiers.shift || modifiers.command;
            let released = !pressed && *self == Self::HeldAlone;
            if !pressed || others {
                *self = Self::Idle;
            } else if !repeat {
                *self = Self::HeldAlone;
            }
            return released && !others;
        }

        let interrupts = matches!(
            event,
            Event::Key { .. }
                | Event::Text(_)
                | Event::PointerButton { .. }
                | Event::MouseWheel { .. }
                | Event::WindowFocused(false)
        );
        if interrupts {
            *self = Self::Idle;
        }
        false
    }
}

#[cfg(test)]
mod tests;
