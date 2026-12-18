// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The window part of the reference profile and screenshots, shared by the spikes.

use eframe::egui::{self, Vec2};

/// The window of the reference profile, in physical pixels at 100 % scale (03 §4.17).
const REFERENCE_WINDOW: Vec2 = Vec2::new(1920.0, 1080.0);

/// Sets the zoom factor to 100 % scale in frame 1 and, once egui uses it, the window to
/// 1920 × 1080 physical pixels in frame 5.
pub fn apply_reference_window(ctx: &egui::Context, frame: u32) {
    match frame {
        1 => {
            let native = ctx.native_pixels_per_point().unwrap_or(1.0);
            ctx.set_zoom_factor(1.0 / native);
        }
        5 => {
            let size = REFERENCE_WINDOW / ctx.pixels_per_point();
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }
        _ => {}
    }
}

/// The window's inner size in pixels and its pixels per point, for the run's header.
pub fn window_line(ctx: &egui::Context) -> String {
    let ppp = ctx.pixels_per_point();
    let native = ctx.native_pixels_per_point().unwrap_or(f32::NAN);
    let inner = ctx.input(|i| i.viewport().inner_rect);
    match inner {
        Some(r) => format!(
            "window: inner {:.0} x {:.0} px, pixels per point {ppp}, native {native}",
            r.width() * ppp,
            r.height() * ppp
        ),
        None => format!("window: inner size unknown, pixels per point {ppp}, native {native}"),
    }
}

/// Saves the next painted frame as a PNG file.
pub fn shot(ctx: &egui::Context, path: std::path::PathBuf) {
    ctx.request_screenshot(move |image| {
        let [w, h] = image.resolution();
        let saved = std::fs::create_dir_all(path.parent().unwrap_or(&path))
            .map_err(|e| e.to_string())
            .and_then(|()| {
                image::save_buffer(
                    &path,
                    image.as_raw(),
                    w as u32,
                    h as u32,
                    image::ExtendedColorType::Rgba8,
                )
                .map_err(|e| e.to_string())
            });
        if let Err(e) = saved {
            eprintln!("could not save {}: {e}", path.display());
        }
    });
}
