// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Saving what the user changed in the main window.

use std::time::Duration;

use eframe::egui::Context;

use super::Workbench;
use crate::docking::full_screen::ScreenChange;

/// How long nothing changes before the arrangement of the windows is saved.
const SAVE_PAUSE: Duration = Duration::from_millis(500);

impl Workbench {
    pub(super) fn note_screen(&mut self, context: &Context, change: Option<ScreenChange>) {
        if let Some(change) = change {
            self.preferences.full_screen = change.monitor();
            self.note_change(context);
        }
    }

    pub(super) fn note_change(&mut self, context: &Context) {
        self.changed_at = Some(context.input(|input| input.time));
    }

    /// Saves once nothing has changed for a moment, or when the window closes.
    pub(super) fn save_when_quiet(&mut self, context: &Context) {
        let Some(changed_at) = self.changed_at else {
            return;
        };
        let (now, is_closing) =
            context.input(|input| (input.time, input.viewport().close_requested()));
        if is_closing || now - changed_at >= SAVE_PAUSE.as_secs_f64() {
            self.save();
        } else {
            context.request_repaint_after(SAVE_PAUSE);
        }
    }

    pub(super) fn save(&mut self) {
        self.changed_at = None;
        self.store.save(&self.preferences);
    }
}
