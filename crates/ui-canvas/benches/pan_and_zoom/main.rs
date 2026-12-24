// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scripted pan and zoom over a large layout (R-NF-1, A3).
//!
//! `cargo bench --locked -p spwk-ui-canvas --bench pan_and_zoom -- --adapter Radeon` opens a window
//! of 1920 × 1080 pixels at 100 % on the graphics adapter whose name contains the word, plays the
//! script and prints the intervals between the frames. Without `--adapter` wgpu chooses.
//! `docs/runbook/reference-profile.md` says how the reference profile is applied.
#![allow(
    unused_crate_dependencies,
    reason = "the benchmark needs only some of the dependencies of the package"
)]

use std::env;
use std::error::Error;
use std::sync::Arc;

use eframe::NativeOptions;
use eframe::Renderer;
use eframe::egui::ViewportBuilder;
use eframe::egui_wgpu::WgpuConfiguration;
use eframe::egui_wgpu::WgpuSetup;
use eframe::egui_wgpu::WgpuSetupCreateNew;
use eframe::wgpu::Adapter;
use eframe::wgpu::Backends;
use eframe::wgpu::PresentMode;
use eframe::wgpu::Surface;

use crate::player::Player;

mod layout;
mod player;
mod report;
mod script;

const TITLE: &str = "Spurwerk: pan and zoom";

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args().skip_while(|argument| argument != "--adapter");
    let adapter = arguments.nth(1);
    let options = NativeOptions {
        viewport: ViewportBuilder::default().with_title(TITLE),
        renderer: Renderer::Wgpu,
        wgpu_options: graphics(adapter),
        ..NativeOptions::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|creation| Ok(Box::new(Player::new(creation)?))),
    )?;
    Ok(())
}

/// Frames as fast as the adapter with `name` in its own name draws them.
fn graphics(name: Option<String>) -> WgpuConfiguration {
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    if cfg!(windows) {
        setup.instance_descriptor.backends = Backends::DX12;
    }
    if let Some(name) = name {
        setup.native_adapter_selector = Some(Arc::new(move |adapters, surface| {
            pick(adapters, surface, &name).ok_or_else(|| {
                let names = adapters.iter().map(|adapter| adapter.get_info().name);
                let names = names.collect::<Vec<_>>().join(", ");
                format!("no adapter with \"{name}\" in its name among: {names}")
            })
        }));
    }
    let mut graphics = WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..WgpuConfiguration::default()
    };
    graphics.surface.present_mode = PresentMode::AutoNoVsync;
    graphics
}

fn pick(adapters: &[Adapter], surface: Option<&Surface<'_>>, name: &str) -> Option<Adapter> {
    let mut adapters = adapters.iter();
    let found = adapters.find(|adapter| {
        adapter.get_info().name.contains(name)
            && surface.is_none_or(|surface| adapter.is_surface_supported(surface))
    });
    found.cloned()
}
