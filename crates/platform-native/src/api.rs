// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

use spwk_ports_platform::api::NativeMenuBar;

pub use crate::data_root_place::locate_data_root;
pub use crate::document_folder::locate_documents;
pub use crate::file_dialogs::FileDialogs;
pub use crate::file_opener::NativeFileOpener;
pub use crate::file_service::NativeFileService;
pub use crate::guide_place::locate_guide;
pub use crate::look::NativeLook;
#[cfg(target_os = "macos")]
pub use crate::menu_bar::MacMenuBar;
pub use crate::system_end::SystemEndWatch;
pub use crate::system_end::watch_system_end;

/// The menu bar of the platform, where it takes the place of the one in the window.
#[cfg(target_os = "macos")]
#[must_use]
pub fn native_menu_bar() -> Option<Box<dyn NativeMenuBar>> {
    Some(Box::new(MacMenuBar::default()))
}

/// The menu bar of the platform, where it takes the place of the one in the window.
#[cfg(not(target_os = "macos"))]
#[must_use]
pub fn native_menu_bar() -> Option<Box<dyn NativeMenuBar>> {
    None
}
