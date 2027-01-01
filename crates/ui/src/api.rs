// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

use eframe::App;
use eframe::NativeOptions;
use eframe::Renderer;
use eframe::egui::Context;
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
pub use crate::help::Guide;
pub use crate::help::GuideFailure;
pub use crate::help::GuideState;
pub use crate::help::GuideTopic;
pub use crate::look::PlatformLooks;
pub use crate::message_desk::MessageDesk;
pub use crate::message_desk::MonitorEntry;
pub use crate::message_desk::NotedMessage;
pub use crate::message_desk::Watching;
pub use crate::operation_desk::OperationBusy;
pub use crate::operation_desk::OperationDesk;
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
pub use crate::project_desk::MissingPart;
pub use crate::project_desk::MissingReason;
pub use crate::project_desk::OpenFailure;
pub use crate::project_desk::ProjectAccess;
pub use crate::project_desk::ProjectDesk;
pub use crate::project_desk::ProjectMessage;
pub use crate::project_desk::ProjectPart;
pub use crate::project_desk::ProjectRequest;
pub use crate::project_desk::ProjectState;
pub use crate::project_desk::SaveProblem;
pub use crate::project_desk::Work;
pub use crate::setup::Setup;
pub use crate::stop_desk::LastStop;
pub use crate::stop_desk::StopDesk;
pub use crate::stop_desk::StopTrigger;
pub use crate::supervision::Supervision;
pub use crate::supervision::WindowWaker;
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

/// Makes the content of the main window with what `setup` gives it, for a program that runs the frames
/// of `context` itself, such as a test without a desktop.
///
/// # Errors
///
/// Returns [`WindowError::Language`] when the source language is not among the languages.
pub fn content(setup: Setup, context: &Context) -> Result<Box<dyn App>, WindowError> {
    let mut workbench = Workbench::new(setup, Platform::current())?;
    workbench.install(context);
    Ok(Box::new(workbench))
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
    let viewport = ViewportBuilder::default()
        .with_title(TITLE)
        .with_min_inner_size(min_size);
    let mut options = NativeOptions {
        viewport,
        renderer: Renderer::Wgpu,
        system_font_fallback: false,
        ..NativeOptions::default()
    };
    prepare_event_loop(&mut options, &mut workbench, has_x11);
    if let Some(place) = workbench.window_place() {
        options.viewport = options
            .viewport
            .with_inner_size(Vec2::from(place.size) * workbench.zoom());
    }
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |creation| {
            workbench.install(&creation.egui_ctx);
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
    match display {
        Display::Wayland => {}
        Display::NoX11 => workbench.note_missing_x11(),
        Display::X11 | Display::X11Session => workbench.take_text_out_of_display(),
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
pub use crate::record_store::MessageRecord;
pub use crate::record_store::RecordProblem;
pub use crate::record_store::RecordStore;
