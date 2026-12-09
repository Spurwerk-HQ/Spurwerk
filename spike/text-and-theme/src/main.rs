// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for O-28 and O-34: text layout, fonts and run-time themes in egui 0.38.
//!
//! Never merged. Usage:
//! `spwk-spike-text-and-theme [--no-system-fonts] [--pack-font <file>]... [--shots <dir>]
//! [--log <file>]`.

mod app;
mod log;
mod platform;
mod samples;
mod shots;
mod themes;

use std::path::PathBuf;

/// Command-line options of the spike.
pub struct Args {
    /// Whether eframe's system font provider is installed (`NativeOptions::system_font_fallback`).
    pub system_fonts: bool,
    /// Font files registered at run time, as a language pack would bring them.
    pub pack_fonts: Vec<PathBuf>,
    /// Directory for the automatic screenshot run; the app quits after it.
    pub shots: Option<PathBuf>,
    /// File that receives every logged change.
    pub log: PathBuf,
}

fn parse_args() -> Args {
    let mut args = Args {
        system_fonts: true,
        pack_fonts: Vec::new(),
        shots: None,
        log: PathBuf::from("spike-log.txt"),
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--no-system-fonts" => args.system_fonts = false,
            "--pack-font" => args.pack_fonts.extend(it.next().map(PathBuf::from)),
            "--shots" => args.shots = it.next().map(PathBuf::from),
            "--log" => args.log = it.next().map_or(args.log, PathBuf::from),
            other => eprintln!("unknown argument {other}"),
        }
    }
    args
}

fn main() -> eframe::Result {
    let args = parse_args();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 760.0])
            .with_title("Spurwerk spike: text and theme"),
        system_font_fallback: args.system_fonts,
        ..Default::default()
    };
    eframe::run_native(
        "spwk-spike-text-and-theme",
        options,
        Box::new(|cc| Ok(Box::new(app::SpikeApp::new(cc, args)))),
    )
}
