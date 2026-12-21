// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The wgpu setup of the spikes: the adapter of the reference profile, the backend and the
//! present mode.

use std::sync::Arc;

use eframe::egui_wgpu::{self, WgpuSetup, WgpuSetupCreateNew};
use eframe::wgpu;

/// Renders on the first adapter whose name contains `adapter` and that supports the window's
/// surface, or on wgpu's own choice for `any`.
pub fn wgpu_options(
    adapter: &str,
    backends: wgpu::Backends,
    present_mode: wgpu::PresentMode,
) -> egui_wgpu::WgpuConfiguration {
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = backends;
    if adapter != "any" {
        let wanted = adapter.to_owned();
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
    options.surface.present_mode = present_mode;
    options.surface.desired_maximum_frame_latency = Some(2);
    options
}
