// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for O-16: panels of a docking layout undocked into native windows of their
//! own, moved to a second monitor, docked back, and the layout restored at the next start
//! (R-UI-2), once with `egui_dock` and once with `egui_tiles`.
//!
//! Never merged. Usage: `spwk-spike-docking --crate dock|tiles [--layout <file>] [--fresh]
//! [--log <file>]`.

mod app;
mod chrome;
mod dock;
mod dock_egui_dock;
mod dock_tiles;
mod layout;
mod log;
mod panel;

use std::path::PathBuf;
use std::process::ExitCode;

use eframe::egui;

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
}

fn parse_args() -> Result<Args, String> {
    let mut kind = None;
    let mut layout = None;
    let mut log = None;
    let mut fresh = false;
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
    })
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
    let title = format!("Docking spike ({})", args.kind.name());
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(&title)
        .with_inner_size(layout::MAIN_SIZE)
        .with_min_inner_size([800.0, 600.0]);
    if let Some(main) = saved.as_ref().map(|s| &s.main) {
        viewport = viewport.with_inner_size(main.inner_size);
        if let Some(pos) = main.outer_pos {
            viewport = viewport.with_position(pos);
        }
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let result = eframe::run_native(
        &title,
        options,
        Box::new(move |_cc| Ok(Box::new(app::SpikeApp::new(args, saved)))),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
