// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for R-NF-21: the synthetic A3 layout of the plan canvas spike extruded into a
//! 3D view with terrain, benchwork, houses and trees, drawn by wgpu inside eframe.
//!
//! Never merged. Usage: `spwk-spike-view3d [--run <name>] [--out <dir>] [--shots <dir>]
//! [--pieces <n>] [--msaa <n>] [--adapter <name part>|any] [--backend dx12|vulkan]
//! [--shadows off|frame|once] [--shadow-size <px>] [--terrain-grid <mm>] [--houses <n>]
//! [--trees <n>] [--sleeper-range <mm>|all] [--vsync] [--native-window]`.

#[path = "../../plan-canvas/src/adapter.rs"]
mod adapter;
mod app;
mod camera;
#[path = "../../plan-canvas/src/geom.rs"]
#[expect(
    dead_code,
    reason = "shared with the plan canvas spike, which uses the rest"
)]
mod geom;
mod gpu;
#[path = "../../plan-canvas/src/layout.rs"]
#[expect(
    dead_code,
    reason = "shared with the plan canvas spike, which uses the rest"
)]
mod layout;
mod math;
mod mesh;
mod pass;
mod record;
mod scene;
mod script;
mod terrain;
#[path = "../../plan-canvas/src/window.rs"]
mod window;

use std::path::PathBuf;

use eframe::wgpu;

use crate::gpu::Shadows;

/// Command-line options of the spike.
pub struct Args {
    /// Name of a scripted run; without it the window is interactive.
    pub run: Option<String>,
    /// Directory that receives one folder per run.
    pub out: PathBuf,
    /// Directory for a screenshot in the middle of each phase.
    pub shots: Option<PathBuf>,
    pub pieces: usize,
    pub msaa: u32,
    /// Part of the adapter name to render on, or `any` for wgpu's own choice.
    pub adapter: String,
    pub backends: wgpu::Backends,
    pub shadows: Shadows,
    pub shadow_size: u32,
    pub terrain_grid_mm: f64,
    pub houses_per_cell: usize,
    pub trees_per_cell: usize,
    /// Sleepers are drawn only in chunks within this distance of the eye; `None` draws all.
    pub sleeper_range_mm: Option<f32>,
    pub present_mode: wgpu::PresentMode,
    /// Applies the window of the reference profile: 1920 × 1080 physical pixels at 100 % scale.
    pub reference_window: bool,
}

fn parse_args() -> Args {
    let mut args = Args {
        run: None,
        out: PathBuf::from("results"),
        shots: None,
        pieces: 5000,
        msaa: 4,
        adapter: String::from("Radeon"),
        backends: wgpu::Backends::DX12,
        shadows: Shadows::Off,
        shadow_size: 4096,
        terrain_grid_mm: 20.0,
        houses_per_cell: 12,
        trees_per_cell: 150,
        sleeper_range_mm: Some(3000.0),
        present_mode: wgpu::PresentMode::AutoNoVsync,
        reference_window: true,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut value = || it.next().unwrap_or_default();
        match a.as_str() {
            "--run" => args.run = Some(value()),
            "--out" => args.out = PathBuf::from(value()),
            "--shots" => args.shots = Some(PathBuf::from(value())),
            "--pieces" => args.pieces = value().parse().unwrap_or(args.pieces),
            "--msaa" => args.msaa = value().parse().unwrap_or(args.msaa),
            "--adapter" => args.adapter = value(),
            "--backend" => {
                args.backends = match value().as_str() {
                    "vulkan" => wgpu::Backends::VULKAN,
                    _ => wgpu::Backends::DX12,
                }
            }
            "--shadows" => {
                args.shadows = match value().as_str() {
                    "frame" => Shadows::EveryFrame,
                    "once" => Shadows::Once,
                    _ => Shadows::Off,
                }
            }
            "--shadow-size" => args.shadow_size = value().parse().unwrap_or(args.shadow_size),
            "--terrain-grid" => {
                args.terrain_grid_mm = value().parse().unwrap_or(args.terrain_grid_mm)
            }
            "--houses" => args.houses_per_cell = value().parse().unwrap_or(args.houses_per_cell),
            "--trees" => args.trees_per_cell = value().parse().unwrap_or(args.trees_per_cell),
            "--sleeper-range" => args.sleeper_range_mm = value().parse().ok(),
            "--vsync" => args.present_mode = wgpu::PresentMode::AutoVsync,
            "--native-window" => args.reference_window = false,
            other => eprintln!("unknown argument {other}"),
        }
    }
    args
}

fn main() -> eframe::Result {
    let args = parse_args();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_position([40.0, 40.0])
            .with_title("Spurwerk spike: 3D view"),
        wgpu_options: adapter::wgpu_options(&args.adapter, args.backends, args.present_mode),
        ..Default::default()
    };
    eframe::run_native(
        "spwk-spike-view3d",
        options,
        Box::new(|cc| Ok(Box::new(app::SpikeApp::new(cc, args)))),
    )
}
