// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menus in the menu bar of the platform (ADR-0056).

use std::sync::mpsc;
use std::sync::mpsc::Receiver;

use eframe::egui::Context;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuBarError;
use spwk_ports_platform::api::NativeMenuBar;

/// The menu bar of the platform with the commands that the user chose in it.
#[derive(Debug)]
pub(crate) struct PlatformMenus {
    bar: Box<dyn NativeMenuBar>,
    chosen: Option<Receiver<CommandId>>,
}

impl PlatformMenus {
    pub(crate) const fn new(bar: Box<dyn NativeMenuBar>) -> Self {
        Self { bar, chosen: None }
    }

    /// Wakes the window of `context` whenever the user chooses one of `commands`.
    pub(crate) fn install(&mut self, commands: Vec<CommandId>, context: &Context) {
        let (sender, chosen) = mpsc::channel();
        let context = context.clone();
        let report = move |command| {
            // Nobody listens any more once the window has closed.
            let _received = sender.send(command);
            context.request_repaint();
        };
        self.bar.install(commands, Box::new(report));
        self.chosen = Some(chosen);
    }

    pub(crate) fn show(&mut self, menus: &[Menu]) -> Result<(), MenuBarError> {
        self.bar.show(menus)
    }

    /// The next command that the user chose.
    pub(crate) fn take_chosen(&self) -> Option<CommandId> {
        self.chosen.as_ref()?.try_recv().ok()
    }
}
