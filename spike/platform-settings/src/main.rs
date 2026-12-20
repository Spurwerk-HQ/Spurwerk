// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway probe for O-83: the platform accessibility settings checked on a machine.
//!
//! Never merged. Usage: `spwk-spike-platform-settings [--log <file>] [--sequence]
//! [--quit-after <seconds>]`. `--sequence` (Windows only) switches the contrast themes, the caret
//! width and the client-area animation with `SystemParametersInfoW` and restores them.

mod log;
#[cfg(target_os = "linux")]
mod portal;
#[cfg(windows)]
mod win;

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::log::Log;

/// Command-line options of the probe.
struct Args {
    log: PathBuf,
    sequence: bool,
    quit_after: Option<Duration>,
}

fn parse_args() -> Args {
    let mut args = Args { log: PathBuf::from("probe-log.txt"), sequence: false, quit_after: None };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--log" => args.log = it.next().map_or(args.log, PathBuf::from),
            "--sequence" => args.sequence = true,
            "--quit-after" => {
                args.quit_after =
                    it.next().and_then(|s| s.parse().ok()).map(Duration::from_secs_f64);
            }
            other => eprintln!("unknown argument {other}"),
        }
    }
    args
}

/// What the window last saw from egui, logged whenever it changes.
#[derive(PartialEq, Debug, Default, Clone)]
struct Seen {
    native_ppp: Option<f32>,
    ppp: f32,
    zoom: f32,
    system_theme: Option<egui::Theme>,
    focused: Option<bool>,
    inner_rect: Option<egui::Rect>,
}

struct ProbeApp {
    log: Log,
    seen: Option<Seen>,
    started: Instant,
    quit_after: Option<Duration>,
    reread: Option<Sender<String>>,
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl eframe::App for ProbeApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (ppp, zoom) = (ctx.pixels_per_point(), ctx.zoom_factor());
        let seen = ctx.input(|i| Seen {
            native_ppp: i.viewport().native_pixels_per_point,
            ppp,
            zoom,
            system_theme: i.raw.system_theme,
            focused: i.viewport().focused,
            inner_rect: i.viewport().inner_rect,
        });
        if self.seen.as_ref() != Some(&seen) {
            let gained = seen.focused == Some(true)
                && self.seen.as_ref().is_some_and(|s| s.focused != Some(true));
            self.log.line(format!(
                "EGUI native_ppp={:?} ppp={} zoom={} system_theme={:?} focused={:?} inner={:?}; \
                 body 14 pt = {:.2} physical px",
                seen.native_ppp,
                seen.ppp,
                seen.zoom,
                seen.system_theme,
                seen.focused,
                seen.inner_rect.map(|r| r.size()),
                14.0 * seen.ppp,
            ));
            if gained && let Some(tx) = &self.reread {
                let _ = tx.send("focus gain".to_owned());
            }
            self.seen = Some(seen);
        }
        let finished = self.done.load(std::sync::atomic::Ordering::SeqCst);
        let timed_out = self.quit_after.is_some_and(|d| self.started.elapsed() >= d);
        if finished || timed_out {
            self.log.line("quitting");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Spurwerk probe: platform accessibility settings (O-83)");
            ui.label("Body text at the default size. The ruler below is 200 logical points wide.");
            let (rect, _) = ui.allocate_exact_size(egui::vec2(200.0, 12.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 0.0, ui.visuals().text_color());
            ui.separator();
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in self.log.tail(60) {
                    ui.monospace(line);
                }
            });
        });
    }

    fn on_exit(&mut self) {
        #[cfg(windows)]
        win::restore_if_needed(&self.log);
        self.log.line("exit");
    }
}

fn main() -> eframe::Result {
    let args = parse_args();
    let log = Log::new(&args.log);
    log.line(format!(
        "probe start; os={} session={:?} wayland={:?} display={:?}",
        std::env::consts::OS,
        std::env::var("XDG_SESSION_TYPE").ok(),
        std::env::var("WAYLAND_DISPLAY").ok(),
        std::env::var("DISPLAY").ok(),
    ));
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    #[cfg(windows)]
    let reread = Some(win::start(&log, args.sequence, done.clone()));
    #[cfg(target_os = "linux")]
    let reread = {
        portal::start(&log);
        None
    };
    #[cfg(not(any(windows, target_os = "linux")))]
    let reread = None;
    if args.sequence && !cfg!(windows) {
        log.line("--sequence is only available on Windows");
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_title("Spurwerk probe: platform settings"),
        ..Default::default()
    };
    let app = ProbeApp {
        log,
        seen: None,
        started: Instant::now(),
        quit_after: args.quit_after,
        reread,
        done,
    };
    eframe::run_native(
        "spwk-spike-platform-settings",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
}
