// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menus, in the window or in the menu bar of the platform (ADR-0056).

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Menu;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::MenuBar;

use super::Workbench;
use super::commands::surroundings;
use crate::command::Command;
use crate::menu_reach::MenuReach;
use crate::menus;
use crate::menus::ItemContext;
use crate::menus::ItemShortcuts;

impl Workbench {
    /// Shows the menus in the window; returns the command that the user chose.
    pub(super) fn menu_bar(&mut self, ui: &mut Ui) -> Option<Command> {
        let menus = self.menus(ui, MenuReach::Everything);
        let label = self.translator.text(MessageId::new("menu-bar"));
        let explain = self.translator.text(MessageId::new("menu-explain"));
        let dismiss = self
            .translator
            .text(MessageId::new("menu-dismiss-explanation"));
        let chosen =
            MenuBar::new("menu-bar", &label, &menus, &explain, &dismiss).show(ui, &self.kit)?;
        self.command(chosen)
    }

    /// Shows the present menus in the menu bar of the platform and returns what the user chose
    /// there; when the platform refuses them, the window gets its own menu bar.
    pub(super) fn follow_platform_menus(
        &mut self,
        context: &Context,
        reach: MenuReach,
    ) -> Option<Command> {
        let menus = self.menus(context, reach);
        let platform_menus = self.platform_menus.as_mut()?;
        if platform_menus.show(&menus).is_err() {
            self.platform_menus = None;
            let text = self.translator.text(MessageId::new("menu-bar-refused"));
            self.notices.push(text.into_owned());
            return None;
        }
        let chosen = platform_menus.take_chosen()?;
        self.command(chosen)
            .filter(|command| reach.allows(*command))
    }

    fn menus(&mut self, context: &Context, reach: MenuReach) -> Vec<Menu> {
        let surroundings = surroundings(context, self.shown, &self.clipboard, &self.project);
        let context = ItemContext {
            translator: &self.translator,
            platform: self.kit.platform(),
            shortcuts: ItemShortcuts::Shown(&self.key_map),
            state: self.views.situation(self.project.state(), surroundings),
            reach,
        };
        menus::describe(&self.key_map, context)
    }

    fn command(&self, id: CommandId) -> Option<Command> {
        let mut commands = self.key_map.commands().iter().copied();
        commands.find(|command| command.id() == id)
    }
}
