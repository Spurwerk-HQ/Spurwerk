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
#[cfg(target_os = "macos")]
use winit::platform::macos::EventLoopBuilderExtMacOS as _;
use winit::window::Window;

#[cfg(target_os = "linux")]
use crate::display::Display;
use crate::docking::desktop;
use crate::workbench::TITLE;
use crate::workbench::Workbench;

pub use crate::attachment_desk::AttachFailure;
pub use crate::autosave::Autosave;
pub use crate::autosave::AutosaveInterval;
pub use crate::autosave::AutosaveSwitch;
pub use crate::autosave::VersionCount;
pub use crate::browser::Browser;
pub use crate::browser::GuideTopic;
pub use crate::browser::Page;
pub use crate::browser::PageFailure;
pub use crate::browser::PageState;
pub use crate::catalogue_desk::ImportFailure;
pub use crate::catalogue_desk::ImportPreview;
pub use crate::catalogue_desk::KnownImport;
pub use crate::catalogue_desk::MissingCollection;
pub use crate::catalogue_desk::UnreadSets;
pub use crate::collection_desk::CollectionAccess;
pub use crate::collection_desk::CollectionFault;
pub use crate::collection_desk::CollectionNotice;
pub use crate::collection_desk::CollectionRequest;
pub use crate::collection_desk::CollectionState;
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
pub use crate::exporters::Exporters;
pub use crate::layout_preview::LayoutPreview;
pub use crate::list_desk::ListPreview;
pub use crate::list_desk::ListPurpose;
pub use crate::list_desk::ListRequest;
pub use crate::list_desk::UnreadPrices;
pub use crate::path_dialog::Places;
pub use crate::preferences::DisplayPath;
pub use crate::preferences::FloatingNotice;
pub use crate::preferences::PreferenceStore;
pub use crate::preferences::Preferences;
pub use crate::preferences::SaveFailure;
pub use crate::preferences::SaveState;
pub use crate::preferences::ShortcutChanges;
pub use crate::preferences::UiScale;
pub use crate::project_desk::Changes;
pub use crate::project_desk::ExportJob;
pub use crate::project_desk::KeptVersion;
pub use crate::project_desk::MissingPart;
pub use crate::project_desk::MissingReason;
pub use crate::project_desk::OpenFailure;
pub use crate::project_desk::OpenedProject;
pub use crate::project_desk::ProjectAccess;
pub use crate::project_desk::ProjectDesk;
pub use crate::project_desk::ProjectMessage;
pub use crate::project_desk::ProjectNotice;
pub use crate::project_desk::ProjectPart;
pub use crate::project_desk::ProjectRequest;
pub use crate::project_desk::ProjectState;
pub use crate::project_desk::SaveProblem;
pub use crate::project_desk::VersionKey;
pub use crate::project_desk::Work;
pub use crate::setup::Setup;
pub use crate::vehicle_preview::VehiclePreview;
pub use crate::workspace::Workspace;
pub use spwk_ui_canvas::api::Wheel;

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
/// `opened` gets the window once, before it shows anything.
///
/// Must be called on the main thread.
///
/// # Errors
///
/// Returns [`WindowError`] when the platform gives no window or no graphics device, or when the
/// source language is not among the languages.
pub fn run(setup: Setup, opened: impl FnOnce(&Window) + 'static) -> Result<(), WindowError> {
    let has_x11 = setup.has_x11;
    let mut workbench = Workbench::new(setup, Platform::current())?;
    let min_size = Vec2::new(MIN_WINDOW_WIDTH.get(), MIN_WINDOW_HEIGHT.get());
    let mut viewport = ViewportBuilder::default()
        .with_title(TITLE)
        .with_min_inner_size(min_size);
    if let Some(place) = workbench.window_place() {
        viewport = viewport.with_inner_size(Vec2::from(place.size) * workbench.zoom());
    }
    let mut options = NativeOptions {
        viewport,
        renderer: Renderer::Wgpu,
        system_font_fallback: false,
        ..NativeOptions::default()
    };
    prepare_event_loop(&mut options, &mut workbench, has_x11);
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |creation| {
            workbench.install(&creation.egui_ctx);
            if let Some(state) = &creation.wgpu_render_state {
                spwk_ui_canvas::api::install(state);
            }
            if let Some(window) = creation.winit_window() {
                if let Some(place) = workbench.window_place() {
                    desktop::restore(window, place, workbench.zoom());
                }
                opened(window);
            }
            Ok(Box::new(workbench))
        }),
    )?;
    Ok(())
}

/// Checks whether a window can be opened as an X11 client.
///
/// Must be called on the main thread of a process that opens no window afterwards, because the
/// platform allows only one attempt. A missing library ends the process.
///
/// # Errors
///
/// Returns [`WindowError`] when no X server answers.
#[cfg(target_os = "linux")]
pub fn try_x11() -> Result<(), WindowError> {
    crate::display::try_x11().map_err(|error| eframe::Error::WinitEventLoop(error).into())
}

/// Follows the choice of the user between Wayland and X11, as far as there is one.
#[cfg(target_os = "linux")]
fn prepare_event_loop(
    options: &mut NativeOptions,
    workbench: &mut Workbench,
    has_x11: fn() -> bool,
) {
    let display = Display::for_process(workbench.display_path(), has_x11);
    if display == Display::NoX11 {
        workbench.note_missing_x11();
    }
    options.event_loop_builder = display.event_loop_builder();
}

/// Leaves the menu bar to the one of `Setup`, which winit would fill with a menu of its own.
#[cfg(target_os = "macos")]
fn prepare_event_loop(
    options: &mut NativeOptions,
    _workbench: &mut Workbench,
    _has_x11: fn() -> bool,
) {
    options.event_loop_builder = Some(Box::new(|builder| {
        builder.with_default_menu(false);
    }));
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const fn prepare_event_loop(
    _options: &mut NativeOptions,
    _workbench: &mut Workbench,
    _has_x11: fn() -> bool,
) {
}
