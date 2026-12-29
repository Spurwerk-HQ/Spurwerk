// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The button that opens a menu (design system 10 §4, 12 §1).

use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::HasPopup;
use eframe::egui::accesskit::Role;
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
use crate::keys;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::menu_list::MenuList;
use crate::state;

/// A square button with a menu, whose title is the name of the button.
#[derive(Clone, Copy)]
pub(crate) struct MenuButton<'a> {
    pub(crate) id: Id,
    pub(crate) menu: &'a Menu,
}

/// The current item of the open menu; none after the pointer opened it.
#[derive(Clone, Copy)]
struct OpenMenu {
    item: Option<usize>,
}

impl MenuButton<'_> {
    /// Adds the button to `ui` and returns the command that the user chose.
    pub(crate) fn show(self, ui: &mut Ui, kit: &Kit) -> Option<CommandId> {
        let size = Vec2::splat(kit.length(LengthToken::SizeTargetMin));
        let (_, rect) = ui.allocate_space(size);
        let button = ui.interact(rect, self.id, Sense::click());
        let open = opened(ui, &button, state::take(ui, self.id));
        self.paint(ui, kit, &button, open.is_some());

        let open = open?;
        if keys::take_cancel(ui, kit) || keys::take(ui, Key::Tab) {
            focus::move_to(ui, button.id);
            return None;
        }
        let list = MenuList {
            id: self.id.with("menu"),
            menu: self.menu,
        };
        let item = list.follow_keys(ui, open.item);
        if item.is_none() {
            focus::hold(ui, button.id, focus::ALL_KEYS);
        }
        let place = Container {
            id: list.id,
            role: Role::Menu,
            name: &self.menu.title,
        };
        let (chosen, PressedOutside(pressed_outside)) =
            floating_list::show(ui, kit, &button, place, |ui| list.show(ui, kit, item))?;
        if chosen.is_some() {
            focus::move_to(ui, button.id);
        } else if !pressed_outside {
            state::keep(ui, self.id, OpenMenu { item });
        }
        chosen
    }

    fn paint(&self, ui: &Ui, kit: &Kit, button: &Response, is_open: bool) {
        let name = &self.menu.title;
        button.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
        ui.accesskit_node_builder(button.id, |node| {
            node.set_has_popup(HasPopup::Menu);
            node.set_expanded(is_open);
        });
        let layout = ControlLayout::new(ui, ControlRole::Toolbar);
        let surface = layout.surface(button.rect);
        if is_open || button.hovered() {
            let fill = kit.colour(ColourToken::SurfaceHover);
            ui.painter().rect_filled(surface, 0.0, fill);
            crate::hover::paint_outline(ui, kit, surface);
        }
        let colour = kit.colour(ColourToken::TextPrimary);
        mark::paint(ui.painter(), kit, button.rect, Mark::More, colour);
        if button.has_focus() && focus::is_visible(ui) {
            focus::paint_ring(ui, kit, button.rect);
        }
    }
}

/// The menu after a click on the button or a key that opens it.
fn opened(ui: &Ui, button: &Response, menu: Option<OpenMenu>) -> Option<OpenMenu> {
    let first = OpenMenu { item: Some(0) };
    if button.clicked() {
        let by_key = keys::take_activation(ui);
        button.request_focus();
        let opened = if by_key {
            first
        } else {
            OpenMenu { item: None }
        };
        return menu.is_none().then_some(opened);
    }
    if menu.is_none() && button.has_focus() && keys::take(ui, Key::ArrowDown) {
        return Some(first);
    }
    menu
}
