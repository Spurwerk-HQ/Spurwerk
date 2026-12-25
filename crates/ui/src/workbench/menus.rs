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
use super::commands::situation;
use crate::command::Command;
use crate::menu_reach::MenuReach;
use crate::menus;

impl Workbench {
    /// Shows the menus in the window; returns the command that the user chose.
    pub(super) fn menu_bar(&mut self, ui: &mut Ui) -> Option<Command> {
        let menus = self.menus(ui, MenuReach::Everything);
        let label = self.translator.text(MessageId::new("menu-bar"));
        let chosen = MenuBar::new("menu-bar", &label, &menus).show(ui, &self.kit)?;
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
        let platform = self.kit.platform();
        let situation = situation(
            context,
            self.shown,
            &mut self.project,
            (&self.views, &self.clipboard),
        );
        menus::describe(&self.translator, platform, &self.key_map, situation, reach)
    }

    fn command(&self, id: CommandId) -> Option<Command> {
        let mut commands = self.key_map.commands().iter().copied();
        commands.find(|command| command.id() == id)
    }
}
