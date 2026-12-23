// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

use eframe::NativeOptions;
use eframe::Renderer;
use eframe::egui::Vec2;
use eframe::egui::ViewportBuilder;

use crate::workbench::Workbench;

pub use crate::workspace::Workspace;

const TITLE: &str = "Spurwerk";

/// Smallest inner size of the main window in logical pixels (design system 05 §7).
const MIN_WINDOW_SIZE: Vec2 = Vec2::new(800.0, 600.0);

/// Why the main window could not run.
#[derive(Debug, thiserror::Error)]
#[error("the main window could not run")]
pub struct WindowError(#[from] eframe::Error);

/// Opens the main window and runs it until the user closes it.
///
/// Must be called on the main thread.
///
/// # Errors
///
/// Returns [`WindowError`] when the platform gives no window or no graphics device.
pub fn run() -> Result<(), WindowError> {
    let viewport = ViewportBuilder::default()
        .with_title(TITLE)
        .with_min_inner_size(MIN_WINDOW_SIZE);
    let options = NativeOptions {
        viewport,
        renderer: Renderer::Wgpu,
        ..NativeOptions::default()
    };
    eframe::run_native(TITLE, options, Box::new(|_context| Ok(Box::new(Workbench))))?;
    Ok(())
}
