// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A small eframe window with AccessKit, to check from the host that its accessibility tree is
//! reachable through the sandbox and read by Orca. Focus moves to the next control on a timer,
//! so a screen reader has something to speak without keys sent to the VM.

use std::time::{Duration, Instant};

use eframe::egui;

use crate::failure::Failure;
use crate::log::Log;

/// Window title; the host-side watcher finds the window by it.
pub const TITLE: &str = "Spurwerk Flatpak spike";
/// Time between two focus moves.
const FOCUS_STEP: Duration = Duration::from_secs(3);
/// Time before the first focus move, for the screen reader to settle on the new window.
const FIRST_FOCUS: Duration = Duration::from_secs(6);

struct SpikeWindow {
    log: Log,
    started: Instant,
    open_for: Duration,
    status: String,
    name: String,
    track_power: bool,
    logged_theme: bool,
    focus_step: usize,
    next_focus: Instant,
}

impl eframe::App for SpikeWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.logged_theme {
            self.logged_theme = true;
            self.log
                .line(format!("egui system theme: {:?}", ctx.system_theme()));
        }
        let mut focusable = Vec::new();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Flatpak spike");
            for label in ["Open Project", "Save Project", "Emergency stop"] {
                let button = ui.button(label);
                if button.clicked() {
                    self.status = format!("{label} pressed");
                }
                focusable.push((label, button.id));
            }
            focusable.push(("Track power", ui.checkbox(&mut self.track_power, "Track power").id));
            ui.horizontal(|ui| {
                ui.label("Project name");
                focusable.push(("Project name", ui.text_edit_singleline(&mut self.name).id));
            });
            ui.label(&self.status);
        });
        if Instant::now() >= self.next_focus {
            if let Some((label, id)) = focusable.get(self.focus_step % focusable.len().max(1)) {
                ctx.memory_mut(|m| m.request_focus(*id));
                self.log.line(format!("focus moved to {label}"));
            }
            self.focus_step += 1;
            self.next_focus += FOCUS_STEP;
        }
        if self.started.elapsed() >= self.open_for {
            self.log.line("closing the window");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

/// Shows the window for `seconds`, then closes it.
///
/// # Errors
///
/// [`Failure::Window`] if eframe cannot open the window.
pub fn run(log: &Log, seconds: u64) -> Result<(), Failure> {
    let started = Instant::now();
    let window = SpikeWindow {
        log: log.clone(),
        started,
        open_for: Duration::from_secs(seconds),
        status: "Ready".to_owned(),
        name: "Spike layout".to_owned(),
        track_power: false,
        logged_theme: false,
        focus_step: 0,
        next_focus: started + FIRST_FOCUS,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([480.0, 320.0])
            .with_title(TITLE),
        ..Default::default()
    };
    eframe::run_native(
        "spwk-spike-flatpak",
        options,
        Box::new(|_cc| Ok(Box::new(window))),
    )
    .map_err(|e| Failure::Window(e.to_string()))
}
