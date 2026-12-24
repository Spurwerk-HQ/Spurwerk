// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::data_root_place::locate_data_root;
pub use crate::document_folder::locate_documents;
pub use crate::file_service::NativeFileService;
pub use crate::font_folders::locate_fonts;
pub use crate::installation::locate_catalogue;
pub use crate::installation::locate_guide;
pub use crate::look::NativeLook;
pub use crate::opener::NativeOpener;
