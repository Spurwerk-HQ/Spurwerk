// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Docked panels in one place, with their header (design system 12 §1).

use eframe::egui::Align;
use eframe::egui::AsIdSalt;
use eframe::egui::Context;
use eframe::egui::Id;
use eframe::egui::Rect;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::Role;
use flieder_egui::navigation::{Bar, Event, Item};
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Menu;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::focus;
use crate::kit::Kit;
use crate::menu_button::MenuButton;
use crate::state;
use crate::tab_strip;
use crate::tab_strip::Tab;
use crate::tab_strip::TabPointer;
use crate::tab_strip::TabStrip;

/// A panel in a header.
#[derive(Clone, Copy, Debug)]
pub struct PanelTab<'a> {
    id: Id,
    title: &'a str,
}

/// Whether the user works in a panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PanelState {
    /// The panel that the user last worked in.
    Current,
    /// Another panel.
    Other,
}

/// Panels in one place, of which one shows its content below the header.
#[derive(Clone, Copy, Debug)]
#[must_use = "a group of panels does nothing until it is shown"]
pub struct PanelGroup<'a> {
    label: &'a str,
    panels: &'a [PanelTab<'a>],
    active: usize,
    state: PanelState,
    menu: &'a Menu,
}

/// What the user did with the header of a group in this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelInput {
    /// Another panel that the user brought to the front.
    pub selected: Option<usize>,
    /// The panel whose title the pointer began to drag.
    pub dragged: Option<usize>,
    /// What the user chose in the menu of the active panel.
    pub command: Option<CommandId>,
    /// Whether the user began to work in the active panel.
    pub entered: bool,
}

impl<'a> PanelTab<'a> {
    /// A panel with a key that is unique in the program and the same wherever the panel is.
    pub fn new(key: impl AsIdSalt, title: &'a str) -> Self {
        let id = Id::unique(("panel", key));
        Self { id, title }
    }
}

/// Moves the keyboard focus to the header of the panel with this key.
pub fn focus_panel(context: &Context, key: impl AsIdSalt) {
    focus::go_to(context, PanelTab::new(key, "").id);
}

impl<'a> PanelGroup<'a> {
    /// The `panels`, with the one at `active` in front and `menu` for it; `label` names the row of
    /// titles.
    pub const fn new(
        label: &'a str,
        panels: &'a [PanelTab<'a>],
        active: usize,
        menu: &'a Menu,
    ) -> Self {
        Self {
            label,
            panels,
            active,
            state: PanelState::Other,
            menu,
        }
    }

    /// Sets whether the user works in the active panel.
    pub const fn state(mut self, state: PanelState) -> Self {
        self.state = state;
        self
    }

    /// Fills the space of `ui` with the header and, below it, the active panel's `content`.
    pub fn show(self, ui: &mut Ui, kit: &Kit, content: impl FnOnce(&mut Ui)) -> PanelInput {
        let mut input = PanelInput {
            selected: None,
            dragged: None,
            command: None,
            entered: false,
        };
        let Some(active) = self.panels.get(self.active) else {
            return input;
        };
        let rect = ui.max_rect();
        let fill = kit.colour(ColourToken::PanelFill);
        ui.painter().rect_filled(rect, 0.0, fill);

        if kit.theme().brand_mode().is_some() {
            self.shared_panel(ui, kit, active, &mut input, content);
            input.entered = is_entered(ui, active.id, rect);
            return input;
        }
        let mut header = rect;
        header.set_height(kit.length(LengthToken::SizeControl));
        let fill = kit.colour(ColourToken::PanelHeaderFill);
        ui.painter().rect_filled(header, 0.0, fill);
        let group = Container {
            id: active.id,
            role: Role::Group,
            name: active.title,
        };
        group.show(ui, |ui| {
            self.scroll_header(ui, kit, active, header, &mut input);
            let mut below = rect;
            below.min.y = header.max.y;
            let body = below.shrink(kit.length(LengthToken::Space3));
            let inside = UiBuilder::new()
                .scope_id(active.id.with("content"))
                .accessibility_parent(ui.unique_id())
                .max_rect(body);
            ui.scope_builder(inside, |ui| {
                ui.set_clip_rect(below.intersect(ui.clip_rect()));
                content(ui);
            });
            ui.expand_to_include_rect(rect);
        });
        input.entered = is_entered(ui, active.id, rect);
        input
    }

    fn scroll_header(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        active: &PanelTab<'_>,
        header: Rect,
        input: &mut PanelInput,
    ) {
        let menu = active.id.with("menu");
        let controls = || self.panels.iter().map(|panel| panel.id).chain([menu]);
        let requested = ui.input(|input| {
            controls().any(|id| input.has_accesskit_action_request(id, Action::ScrollIntoView))
        });
        let first = self.panels.first().unwrap_or(active);
        let size = first.id.with("header-size");
        let resized = state::take::<Vec2>(ui, size).is_some_and(|before| before != header.size());
        state::keep(ui, size, header.size());
        let area = UiBuilder::new()
            .scope_id(first.id.with("header"))
            .max_rect(header);
        ui.scope_builder(area, |ui| {
            let gap = kit.length(LengthToken::Space2);
            let target = kit.length(LengthToken::SizeTargetMin);
            let least = self
                .panels
                .iter()
                .fold(header.height(), |width, _| width + target + gap);
            let width = if least > header.width() {
                let padding = kit.length(LengthToken::Space3);
                self.panels.iter().fold(header.height(), |width, panel| {
                    let label = tab_strip::label_width(ui, kit, TextToken::BodyStrong, panel.title);
                    // The focused title needs the scroll area's clearance on both edges.
                    let title = (label + 2.0 * padding)
                        .min(header.width() - 2.0 * gap)
                        .max(target);
                    width + title + gap
                })
            } else {
                header.width()
            };
            ScrollArea::horizontal()
                .min_scrolled_width(target)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let mut row = ui.available_rect_before_wrap();
                    row.set_width(width);
                    self.header(ui, kit, (active.id, row), input);
                    if let Some(focused) = focused_control(ui)
                        && (focused.gained_focus() || resized)
                        && controls().any(|id| id == focused.id)
                        && !ui.clip_rect().contains_rect(focused.rect)
                    {
                        ui.scroll_to_rect(focused.rect, Some(Align::Center));
                    }
                });
        });
        let entered = controls().any(|id| {
            ui.read_response(id)
                .is_some_and(|control| control.gained_focus())
        });
        if (requested || entered) && !ui.clip_rect().contains_rect(header) {
            ui.scroll_to_rect(header, Some(Align::Center));
        }
    }

    fn shared_panel(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        active: &PanelTab<'_>,
        input: &mut PanelInput,
        content: impl FnOnce(&mut Ui),
    ) {
        let first = self.panels.first().unwrap_or(active);
        let area = ui.make_persistent_id(first.id.with("viewport"));
        flieder_egui::workspace::panel_viewport(ui, area, active.title, |ui| {
            let items: Vec<_> = self
                .panels
                .iter()
                .map(|panel| Item::tab(panel.id, panel.title))
                .collect();
            let bar = Bar::new(first.id.with("titles"), self.label, &items);
            if let Some(key) = focus::focused(ui)
                && self.panels.iter().any(|panel| panel.id == key)
            {
                bar.focus_item(ui, key);
            }
            let menu = MenuButton {
                id: active.id.with("menu"),
                menu: self.menu,
            };
            let (event, command) = bar.panel_tabs_with(
                ui,
                active.id,
                kit.length(LengthToken::SizeTargetMin),
                |ui| menu.show(ui, kit),
            );
            input.command = command;
            let index = |key| self.panels.iter().position(|panel| panel.id == key);
            match event {
                Some(Event::Select(key)) if key != active.id => input.selected = index(key),
                Some(Event::Drag(key)) => input.dragged = index(key),
                _ => {}
            }

            flieder_egui::navigation::tab_panel(
                ui,
                active.id.with("content"),
                active.title,
                |ui| {
                    let inset = kit.length(LengthToken::Space3);
                    let mut body = ui.available_rect_before_wrap();
                    body.min.y += (inset - ui.spacing().item_spacing.y).max(0.0);
                    body.max.y = (body.max.y - inset)
                        .max(body.min.y + kit.length(LengthToken::SizeTargetMin) + inset);
                    body.min.x += inset;
                    body.max.x -= inset;
                    ui.scope_builder(UiBuilder::new().max_rect(body), content);
                },
            );
        });
    }

    fn header(&self, ui: &mut Ui, kit: &Kit, (id, place): (Id, Rect), input: &mut PanelInput) {
        let (mut titles, button) = place.split_left_right_at_x(place.max.x - place.height());
        titles.max.x -= kit.length(LengthToken::Space2);
        ui.scope_builder(UiBuilder::new().max_rect(titles), |ui| {
            self.titles(ui, kit, id, input);
        });

        let menu = MenuButton {
            id: id.with("menu"),
            menu: self.menu,
        };
        let on_menu = ui.scope_builder(UiBuilder::new().max_rect(button), |ui| menu.show(ui, kit));
        input.command = on_menu.inner;
    }

    fn titles(&self, ui: &mut Ui, kit: &Kit, id: Id, input: &mut PanelInput) {
        let items: Vec<_> = self
            .panels
            .iter()
            .map(|p| Item::tab(p.id, p.title))
            .collect();
        let group = self.panels.first().map_or(id, |panel| panel.id);
        let bar = Bar::new(group.with("titles"), self.label, &items);
        let remembered = group.with("shared-title-focus");
        if kit.theme().brand_mode().is_some()
            && bar.tabs_width(ui, id) <= ui.available_width().min(ui.clip_rect().width())
        {
            if let Some(key) = focus::focused(ui)
                && self.panels.iter().any(|panel| panel.id == key)
            {
                bar.focus_item(ui, key);
            }
            let index = |key| self.panels.iter().position(|panel| panel.id == key);
            match bar.panel_tabs(ui, id) {
                Some(Event::Select(key)) if key != id => input.selected = index(key),
                Some(Event::Drag(key)) => input.dragged = index(key),
                _ => {}
            }
            if let Some(control) = focused_control(ui)
                && control.layer_id == ui.layer_id()
                && ui.min_rect().contains(control.rect.center())
            {
                state::keep(ui, remembered, control.id);
            }
            return;
        }
        if let Some(key) = state::take::<Id>(ui, remembered)
            && focus::focused(ui) == Some(key)
        {
            focus::move_to(ui, id);
        }
        let tabs: Vec<_> = self
            .panels
            .iter()
            .map(|panel| Tab {
                id: panel.id,
                name: panel.title,
            })
            .collect();
        let strip = TabStrip {
            id: id.with("titles"),
            label: self.label,
            tabs: &tabs,
            selected_style: match self.state {
                PanelState::Current => TextToken::BodyStrong,
                PanelState::Other => TextToken::Body,
            },
            pointer: TabPointer::ClickAndDrag,
        };
        let on_strip = strip.show(ui, kit, self.active);
        let selection = on_strip.clicked.unwrap_or(on_strip.current);
        input.selected = (selection != self.active).then_some(selection);
        input.dragged = on_strip.dragged;
    }
}

// egui can surrender composite focus when reading a response during a click on its child.
fn focused_control(ui: &Ui) -> Option<eframe::egui::Response> {
    if ui.input(|input| input.pointer.any_click()) {
        return None;
    }
    ui.read_response(focus::focused(ui)?)
}

/// Whether the pointer was pressed in `rect` or the focus moved into it in this pass.
fn is_entered(ui: &Ui, id: Id, rect: Rect) -> bool {
    let is_here = |place: Rect| rect.contains(place.center());
    let id = id.with("focus");
    let focused = focus::focused(ui);
    let before: Option<Option<Id>> = state::take(ui, id);
    state::keep(ui, id, focused);
    let focus_came = before != Some(focused)
        && focused_control(ui)
            .is_some_and(|one| one.layer_id == ui.layer_id() && is_here(one.rect));
    let pressed_at = ui.input(|input| {
        let pointer = &input.pointer;
        pointer
            .any_pressed()
            .then(|| pointer.interact_pos())
            .flatten()
    });
    let is_pressed = pressed_at.is_some_and(|position| {
        rect.contains(position) && ui.layer_id_at(position) == Some(ui.layer_id())
    });
    focus_came || is_pressed
}

#[cfg(test)]
mod tests;
