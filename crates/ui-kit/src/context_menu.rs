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
use flieder_egui::collections::MenuPlace as Anchor;
use flieder_egui::navigation::Bar;
use flieder_egui::navigation::ContextMenuOutcome;
use flieder_egui::navigation::Event;
use flieder_egui::navigation::close_context_menu;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Menu;

use crate::keys;
use crate::menu_bar::Target;
use crate::menu_bar::commands;

#[cfg(test)]
mod tests;

/// Where the user asked for a context menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuPlace {
    /// The element that gets the focus back.
    owner: Id,
    anchor: Anchor,
    requested_at: u64,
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
                requested_at: ui.ctx().cumulative_pass_nr(),
                anchor: Anchor::Pointer(at),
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
                requested_at: ui.ctx().cumulative_pass_nr(),
                anchor: Anchor::Keyboard(seen.unwrap_or(Rect::from_pos(owner.rect.center()))),
            }
        })
    }

    /// Discards an open menu when a different command changes the view.
    pub fn close(self, ui: &Ui) {
        close_context_menu(ui, self.owner.with("context-menu"));
    }

    /// The point of the pointer, unless the user asked without it.
    #[must_use]
    pub fn pointed(&self) -> Option<Pos2> {
        if let Anchor::Pointer(at) = self.anchor {
            Some(at)
        } else {
            None
        }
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
    explain: &'a str,
    dismiss: &'a str,
}

impl<'a> ContextMenu<'a> {
    /// Uses the original target and localised names for the explanation controls.
    pub const fn new(place: MenuPlace, menu: &'a Menu, explain: &'a str, dismiss: &'a str) -> Self {
        Self {
            place,
            menu,
            explain,
            dismiss,
        }
    }

    /// Presents the same menu until the user chooses or dismisses it.
    #[must_use]
    pub fn show(self, ui: &Ui) -> MenuOutcome {
        let place = self.place;
        let Some(opener) = ui.ctx().read_response(place.owner) else {
            place.close(ui);
            return MenuOutcome::Closed;
        };
        let request = (place.requested_at == ui.ctx().cumulative_pass_nr()).then_some(place.anchor);
        let items = commands(self.menu);
        let bar = Bar::new(place.owner.with("context-menu"), &self.menu.title, &items)
            .focus_disabled()
            .without_pointer_preselection()
            .reason_actions(self.explain, self.dismiss);
        match bar.context_menu_for(ui, &opener, request) {
            ContextMenuOutcome::Open => MenuOutcome::Open,
            ContextMenuOutcome::Chosen(Event::Activate(Target::Command(id))) => {
                MenuOutcome::Chosen(id)
            }
            ContextMenuOutcome::Closed | ContextMenuOutcome::Chosen(_) | _ => MenuOutcome::Closed,
        }
    }
}
