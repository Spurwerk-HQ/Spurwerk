// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A panel released outside its window where the desktop does not tell the place (ADR-0040).

use std::time::Duration;

use eframe::egui::Context;

use crate::docking::arrangement::DockWindow;
use crate::docking::panel::Panel;

/// How long another window has to report the pointer after the release.
const WAIT: Duration = Duration::from_millis(250);

/// Waits for the window under the pointer.
///
/// While a button is held, only the window that the drag began in gets the pointer. After the
/// release the desktop gives it to the window below, if that is one of the program.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReleasedPanel {
    panel: Panel,
    host: DockWindow,
    released: f64,
}

impl ReleasedPanel {
    /// Begins to wait for `panel`, which was dragged out of `host` in the window of `context`.
    pub(crate) fn new(context: &Context, panel: Panel, host: DockWindow) -> Self {
        context.request_repaint_after(WAIT);
        Self {
            panel,
            host,
            released: context.input(|input| input.time),
        }
    }

    pub(crate) const fn panel(&self) -> Panel {
        self.panel
    }

    /// Whether the panel goes into `window`, which `context` draws.
    pub(crate) fn is_over(&self, context: &Context, window: DockWindow) -> bool {
        window != self.host && context.input(|input| input.pointer.has_pointer())
    }

    /// Whether no window is going to report the pointer any more.
    pub(crate) fn is_lost(&self, context: &Context) -> bool {
        let waited = context.input(|input| input.time) - self.released;
        let is_lost = waited > WAIT.as_secs_f64();
        if !is_lost {
            context.request_repaint_after(WAIT);
        }
        is_lost
    }
}
