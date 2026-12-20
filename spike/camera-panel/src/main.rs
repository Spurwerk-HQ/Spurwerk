// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway UI prototype: the camera panel and the train camera in the throttle, in three
//! variants, with fake cameras only. Never merged.
//!
//! `--variant a|b|c` picks the first variant, `--scenario live|stalled|lost|unconfigured` puts
//! the cameras in a fixed situation, `--shots <dir>` takes a screenshot of every variant in every
//! scenario and exits, --float starts with the camera panel in its own window.

mod app;
mod feed;
mod scenario;
mod shots;
mod throttle;
mod variants;
mod view;

use std::path::PathBuf;

use eframe::egui;

use scenario::Scenario;

/// Command-line options.
pub struct Args {
    pub variant: usize,
    pub scenario: Option<Scenario>,
    pub shots: Option<PathBuf>,
    pub float: bool,
}

fn parse() -> Result<Args, String> {
    let mut args = Args {
        variant: 0,
        scenario: None,
        shots: None,
        float: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut value = || it.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--variant" => {
                args.variant = match value()?.as_str() {
                    "a" => 0,
                    "b" => 1,
                    "c" => 2,
                    v => return Err(format!("unknown variant {v}")),
                }
            }
            "--scenario" => {
                let v = value()?;
                args.scenario = Some(Scenario::parse(&v).ok_or(format!("unknown scenario {v}"))?);
            }
            "--shots" => args.shots = Some(PathBuf::from(value()?)),
            "--float" => args.float = true,
            _ => return Err(format!("unknown argument {a}")),
        }
    }
    Ok(args)
}

fn main() -> Result<(), String> {
    let args = parse()?;
    if let Some(dir) = &args.shots {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Spurwerk prototype: camera panel")
            .with_inner_size([1600.0, 900.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Spurwerk prototype: camera panel",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(app::App::new(&args)))
        }),
    )
    .map_err(|e| e.to_string())
}
