// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

use eframe::NativeOptions;
use eframe::Renderer;
use eframe::egui::Vec2;
use eframe::egui::ViewportBuilder;
use spwk_theme::api::MIN_WINDOW_HEIGHT;
use spwk_theme::api::MIN_WINDOW_WIDTH;
use spwk_theme::api::ThemeError;

use crate::workbench::Workbench;

pub use crate::workspace::Workspace;

const TITLE: &str = "Spurwerk";

/// Why the main window could not run.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WindowError {
    /// The bundled default theme cannot be used.
    #[error("the default theme is damaged")]
    Theme(#[from] ThemeError),
    /// The platform gives no window or no graphics device.
    #[error("the main window could not run")]
    Window(#[from] eframe::Error),
}

/// Opens the main window and runs it until the user closes it.
///
/// Must be called on the main thread.
///
/// # Errors
///
/// Returns [`WindowError`] when the default theme is damaged or the platform gives no window or no
/// graphics device.
pub fn run() -> Result<(), WindowError> {
    let theme = spwk_theme::api::dark()?;
    let min_size = Vec2::new(MIN_WINDOW_WIDTH.get(), MIN_WINDOW_HEIGHT.get());
    let viewport = ViewportBuilder::default()
        .with_title(TITLE)
        .with_min_inner_size(min_size);
    let options = NativeOptions {
        viewport,
        renderer: Renderer::Wgpu,
        ..NativeOptions::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |creation| {
            spwk_ui_kit::api::apply_theme(&creation.egui_ctx, &theme);
            Ok(Box::new(Workbench))
        }),
    )?;
    Ok(())
}
