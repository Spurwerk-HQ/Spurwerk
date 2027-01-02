// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::archive::MAX_ARCHIVE_SIZE;
pub use crate::archive::unpack;
pub use crate::error::PackError;
pub use crate::error::PackProblem;
pub use crate::font::PackFont;
pub use crate::font::check_font;
pub use crate::font_search::MAX_FONT_SIZE;
pub use crate::font_search::find_font;
pub use crate::library::InstallTarget;
pub use crate::library::check_installation;
pub use crate::library::check_pack_names;
pub use crate::library::create;
pub use crate::library::install;
pub use crate::library::remove;
pub use crate::pack::PackContent;
pub use crate::pack::PackFile;
pub use crate::pack::PackShape;
pub use crate::pack_folder::read_folder;
pub use crate::pack_folder::read_packs;
