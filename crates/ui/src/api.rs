// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

use eframe::NativeOptions;
use eframe::Renderer;
use eframe::egui::Vec2;
use eframe::egui::ViewportBuilder;
use spwk_l10n::api::LanguageError;
use spwk_theme::api::MIN_WINDOW_HEIGHT;
use spwk_theme::api::MIN_WINDOW_WIDTH;
use spwk_ui_kit::api::Platform;

use crate::docking::desktop;
use crate::workbench::TITLE;
use crate::workbench::Workbench;

pub use crate::docking::area::Area;
pub use crate::docking::area::Direction;
pub use crate::docking::area::Group;
pub use crate::docking::area::Part;
pub use crate::docking::area::Split;
pub use crate::docking::arrangement::Arrangement;
pub use crate::docking::arrangement::Arrangements;
pub use crate::docking::arrangement::FloatingWindow;
pub use crate::docking::arrangement::WindowKey;
pub use crate::docking::arrangement::WindowPlace;
pub use crate::docking::monitor::ChosenMonitor;
pub use crate::docking::panel::Panel;
pub use crate::preferences::FloatingNotice;
pub use crate::preferences::PreferenceStore;
pub use crate::preferences::Preferences;
pub use crate::preferences::SaveFailure;
pub use crate::preferences::SaveState;
pub use crate::preferences::ShortcutChanges;
pub use crate::preferences::UiScale;
pub use crate::workbench::Setup;
pub use crate::workspace::Workspace;

/// Why the main window could not run.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WindowError {
    /// The platform gives no window or no graphics device.
    #[error("the main window could not run")]
    Window(#[from] eframe::Error),
    /// No language can be shown.
    #[error("no language can be shown")]
    Language(#[from] LanguageError),
}

/// Opens the main window with what `setup` gives it and runs it until the user closes it.
///
/// Must be called on the main thread.
///
/// # Errors
///
/// Returns [`WindowError`] when the platform gives no window or no graphics device, or when the
/// source language is not among the languages.
pub fn run(setup: Setup) -> Result<(), WindowError> {
    let workbench = Workbench::new(setup, Platform::current())?;
    let min_size = Vec2::new(MIN_WINDOW_WIDTH.get(), MIN_WINDOW_HEIGHT.get());
    let mut viewport = ViewportBuilder::default()
        .with_title(TITLE)
        .with_min_inner_size(min_size);
    if let Some(place) = workbench.window_place() {
        viewport = viewport.with_inner_size(Vec2::from(place.size) * workbench.zoom());
    }
    let options = NativeOptions {
        viewport,
        renderer: Renderer::Wgpu,
        system_font_fallback: false,
        ..NativeOptions::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |creation| {
            workbench.install(&creation.egui_ctx);
            if let Some((window, place)) = creation.winit_window().zip(workbench.window_place()) {
                desktop::restore(window, place, workbench.zoom());
            }
            Ok(Box::new(workbench))
        }),
    )?;
    Ok(())
}
