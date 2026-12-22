// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for O-16 and O-89: panels of a docking layout undocked into native windows of
//! their own, moved to a second monitor, docked back, and the layout restored at the next start
//! (R-UI-2), once with `egui_dock` and once with `egui_tiles`; under XWayland, with a drop
//! resolved by the pointer's enter where positions are unknown, and with full screen on a chosen
//! monitor (R-UI-30).
//!
//! Never merged. Usage: `spwk-spike-docking --crate dock|tiles [--layout <file>] [--fresh]
//! [--log <file>] [--x11 | --x11-unprobed] [--drop-wait-ms <ms>] [--maximized]`.

mod a11y;
mod app;
mod backend;
mod chrome;
mod dock;
mod dock_egui_dock;
mod dock_tiles;
mod fullscreen;
mod layout;
mod log;
mod panel;
mod watch;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use eframe::egui;

use crate::backend::Backend;
use crate::log::EventLog;

/// The docking crate under test.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CrateKind {
    EguiDock,
    EguiTiles,
}

impl CrateKind {
    /// The crate's name and version, as in `Cargo.toml`.
    pub fn name(self) -> &'static str {
        match self {
            CrateKind::EguiDock => "egui_dock 0.23.0",
            CrateKind::EguiTiles => "egui_tiles 0.19.0",
        }
    }
}

/// Command-line options of the spike.
pub struct Args {
    pub kind: CrateKind,
    /// The layout file, read at start unless `fresh` and written at exit.
    pub layout: PathBuf,
    pub fresh: bool,
    /// The event log, appended to.
    pub log: PathBuf,
    pub backend: Backend,
    /// How long a release outside a window at an unknown position waits for another of the
    /// spike's windows to report the pointer's enter; `None` opens a new float at once.
    pub drop_wait: Option<Duration>,
    /// Opens the main window maximised, so that its tabs sit at known places on the monitor.
    pub maximized: bool,
    /// Panels to float into windows of their own shortly after the start, one by one.
    pub float: Vec<panel::Panel>,
    pub stop_live: a11y::StopLive,
}

fn parse_args() -> Result<Args, String> {
    let mut kind = None;
    let mut layout = None;
    let mut log = None;
    let mut fresh = false;
    let mut backend = Backend::Native;
    let mut drop_wait = None;
    let mut maximized = false;
    let mut float = Vec::new();
    let mut stop_live = a11y::StopLive::All;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--crate" => {
                kind = Some(match args.next().as_deref() {
                    Some("dock") => CrateKind::EguiDock,
                    Some("tiles") => CrateKind::EguiTiles,
                    other => return Err(format!("--crate takes dock or tiles, not {other:?}")),
                });
            }
            "--layout" => layout = args.next().map(PathBuf::from),
            "--log" => log = args.next().map(PathBuf::from),
            "--fresh" => fresh = true,
            "--x11" => backend = Backend::X11,
            "--x11-unprobed" => backend = Backend::X11Unprobed,
            "--maximized" => maximized = true,
            "--float" => {
                for name in args.next().unwrap_or_default().split(',') {
                    let panel = panel::Panel::ALL.into_iter().find(|p| p.title() == name);
                    float.push(panel.ok_or_else(|| format!("no panel {name}"))?);
                }
            }
            "--stop-live" => {
                stop_live = match args.next().as_deref() {
                    Some("all") => a11y::StopLive::All,
                    Some("focused") => a11y::StopLive::Focused,
                    other => return Err(format!("--stop-live takes all or focused, not {other:?}")),
                };
            }
            "--drop-wait-ms" => {
                let ms = args
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .ok_or("--drop-wait-ms takes milliseconds")?;
                drop_wait = Some(Duration::from_millis(ms));
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let kind = kind.ok_or("--crate dock|tiles is required")?;
    let stem = match kind {
        CrateKind::EguiDock => "dock",
        CrateKind::EguiTiles => "tiles",
    };
    Ok(Args {
        kind,
        layout: layout.unwrap_or_else(|| PathBuf::from(format!("layout-{stem}.json"))),
        fresh,
        log: log.unwrap_or_else(|| PathBuf::from(format!("events-{stem}.log"))),
        backend,
        drop_wait,
        maximized,
        float,
        stop_live,
    })
}

fn options(
    saved: Option<&layout::LayoutFile>,
    maximized: bool,
    hook: Option<eframe::EventLoopBuilderHook>,
    title: &str,
) -> eframe::NativeOptions {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(layout::MAIN_SIZE)
        .with_min_inner_size([800.0, 600.0])
        .with_maximized(maximized);
    if let Some(main) = saved.map(|s| &s.main) {
        viewport = viewport.with_inner_size(main.inner_size);
        if let Some(pos) = main.outer_pos {
            viewport = viewport.with_position(pos);
        }
        if let Some(full) = &main.fullscreen {
            viewport = viewport.with_monitor(full.index);
        }
    }
    eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        event_loop_builder: hook,
        ..Default::default()
    }
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let saved = if args.fresh {
        None
    } else {
        match layout::read(&args.layout, args.kind) {
            Ok(saved) => saved,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
    };
    let mut log = EventLog::open(&args.log);
    let mut notes = Vec::new();
    let hook = backend::hook(args.backend, &mut notes);
    for note in &notes {
        log.event(note);
    }
    let title = format!("Docking spike ({})", args.kind.name());
    let unprobed = args.backend == Backend::X11Unprobed;
    let maximized = args.maximized;
    let first = options(saved.as_ref(), maximized, hook, &title);
    let retry_saved = if unprobed { saved.clone() } else { None };
    let result = eframe::run_native(
        &title,
        first,
        Box::new(move |cc| Ok(Box::new(app::SpikeApp::new(args, saved, cc)))),
    );
    let result = match result {
        Err(e) if unprobed => {
            log.event(&format!(
                "run_native for X11 failed: {e}; second run_native natively"
            ));
            let second = options(retry_saved.as_ref(), maximized, None, &title);
            eframe::run_native(
                &title,
                second,
                Box::new(|_cc| Err("the second run_native started a window".into())),
            )
        }
        other => other,
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            log.event(&format!("run_native failed: {e}"));
            ExitCode::FAILURE
        }
    }
}
