// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for R-NF-1: a synthetic A3 layout panned and zoomed in egui, drawn from
//! retained wgpu buffers per tile with level of detail and R*-tree culling.
//!
//! Never merged. Usage: `spwk-spike-plan-canvas [--run <name>] [--out <dir>] [--shots <dir>]
//! [--pieces <n>]
//! [--msaa <n>] [--adapter <name part>|any] [--backend dx12|vulkan] [--egui-tracks]
//! [--no-polarity] [--vsync] [--native-window]`.

mod app;
mod geom;
mod gpu;
mod layout;
mod record;
mod script;
mod tess;
mod view;

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui_wgpu::{self, WgpuSetup, WgpuSetupCreateNew};
use eframe::wgpu;

/// Command-line options of the spike.
pub struct Args {
    /// Name of a scripted run; without it the window is interactive.
    pub run: Option<String>,
    /// Directory that receives one folder per run.
    pub out: PathBuf,
    /// Directory for a screenshot at the end of each phase; such a run is not a measurement.
    pub shots: Option<PathBuf>,
    pub pieces: usize,
    pub msaa: u32,
    /// Part of the adapter name to render on, or `any` for wgpu's own choice.
    pub adapter: String,
    pub backends: wgpu::Backends,
    /// Draws the tracks as egui shapes instead of retained buffers, for comparison.
    pub egui_tracks: bool,
    pub polarity: bool,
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
        egui_tracks: false,
        polarity: true,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        reference_window: true,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--run" => args.run = it.next(),
            "--out" => args.out = it.next().map_or(args.out, PathBuf::from),
            "--shots" => args.shots = it.next().map(PathBuf::from),
            "--pieces" => args.pieces = it.next().and_then(|v| v.parse().ok()).unwrap_or(5000),
            "--msaa" => args.msaa = it.next().and_then(|v| v.parse().ok()).unwrap_or(4),
            "--adapter" => args.adapter = it.next().unwrap_or(args.adapter),
            "--backend" => {
                args.backends = match it.next().as_deref() {
                    Some("vulkan") => wgpu::Backends::VULKAN,
                    _ => wgpu::Backends::DX12,
                }
            }
            "--egui-tracks" => args.egui_tracks = true,
            "--no-polarity" => args.polarity = false,
            "--vsync" => args.present_mode = wgpu::PresentMode::AutoVsync,
            "--native-window" => args.reference_window = false,
            other => eprintln!("unknown argument {other}"),
        }
    }
    args
}

fn wgpu_options(args: &Args) -> egui_wgpu::WgpuConfiguration {
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = args.backends;
    if args.adapter != "any" {
        let wanted = args.adapter.clone();
        setup.native_adapter_selector = Some(Arc::new(move |adapters, surface| {
            adapters
                .iter()
                .find(|a| {
                    a.get_info().name.contains(&wanted)
                        && surface.is_none_or(|s| a.is_surface_supported(s))
                })
                .cloned()
                .ok_or_else(|| {
                    let names: Vec<String> = adapters.iter().map(|a| a.get_info().name).collect();
                    format!("no adapter named like {wanted:?} among {names:?}")
                })
        }));
    }
    let mut options = egui_wgpu::WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..Default::default()
    };
    options.surface.present_mode = args.present_mode;
    options.surface.desired_maximum_frame_latency = Some(2);
    options
}

fn main() -> eframe::Result {
    let args = parse_args();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_position([40.0, 40.0])
            .with_title("Spurwerk spike: plan canvas"),
        multisampling: args.msaa as u16,
        wgpu_options: wgpu_options(&args),
        ..Default::default()
    };
    eframe::run_native(
        "spwk-spike-plan-canvas",
        options,
        Box::new(|cc| Ok(Box::new(app::SpikeApp::new(cc, args)))),
    )
}
