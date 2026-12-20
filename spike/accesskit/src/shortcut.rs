// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The emergency-stop shortcut Shift+Escape and the probe that checks it (design system 16 §5).

use eframe::egui::{self, Key, Modifiers, Popup};

use crate::app::{Dialog, SpikeApp};
use crate::probe::{Due, Probe, Setup};

impl SpikeApp {
    /// Takes Shift+Escape before any widget of this frame can see it and stops all trains.
    ///
    /// Runs first in the frame; a plain Escape is left to egui and only logged.
    pub(crate) fn stop_shortcut(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Escape)) {
            let state = self.ui_state(ctx);
            self.log
                .line(format!("Shift+Escape reached the app first; {state}"));
            self.emergency_stop();
        } else if ctx.input(|i| i.key_pressed(Key::Escape)) {
            let state = self.ui_state(ctx);
            self.log.line(format!("Escape left to egui; {state}"));
        }
    }

    /// Runs the step of the probe that is due, if one is running.
    pub(crate) fn drive_probe(&mut self, ctx: &egui::Context) {
        let Some(due) = self.probe.as_mut().and_then(Probe::due) else {
            if let Some(p) = &self.probe {
                ctx.request_repaint_after(p.wait());
            }
            return;
        };
        match due {
            Due::Setup(s) => self.set_up(ctx, s.setup),
            Due::Ready(n, s) => {
                let state = self.ui_state(ctx);
                self.log.line(format!(
                    "probe ready {n}: {}; keys {}; {state}",
                    s.name, s.keys
                ));
            }
            Due::Result(n, s) => {
                let state = self.ui_state(ctx);
                self.log
                    .line(format!("probe result {n}: {}; {state}", s.name));
            }
            Due::Reset => {
                if self.estop {
                    self.release_stop();
                }
                if self.dialog != Dialog::Closed {
                    self.close_dialog();
                }
                Popup::close_all(ctx);
            }
            Due::Finished => {
                self.probe = None;
                self.log.line("probe finished");
            }
        }
        if let Some(p) = &self.probe {
            ctx.request_repaint_after(p.wait());
        }
    }

    fn set_up(&mut self, ctx: &egui::Context, setup: Setup) {
        match setup {
            Setup::Focus(key) => match self.ids.get(key) {
                Some(id) => ctx.memory_mut(|m| m.request_focus(*id)),
                None => self
                    .log
                    .line(format!("probe: no widget registered as {key}")),
            },
            Setup::FocusObject(i) => self.canvas.focus(i),
            Setup::OpenMenu(key) => match self.ids.get(key) {
                Some(id) => Popup::open_id(ctx, id.with("popup")),
                None => self.log.line(format!("probe: no menu registered as {key}")),
            },
            Setup::OpenDialog => self.dialog = Dialog::Opening,
        }
    }

    /// The parts of the UI state that Escape could cancel, for the log.
    pub(crate) fn ui_state(&self, ctx: &egui::Context) -> String {
        let focus = self.focus_name(ctx.memory(|m| m.focused()));
        let dialog = match self.dialog {
            Dialog::Closed => "closed",
            Dialog::Opening | Dialog::Open => "open",
        };
        format!(
            "focus {focus}, popup open {}, dialog {dialog}, stop {}, name field {:?}",
            Popup::is_any_open(ctx),
            self.estop,
            self.ids.get("insp.name")
        )
    }
}
