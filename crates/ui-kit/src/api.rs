// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.
//!
//! The crates of the UI share egui's types, since a component draws into an egui `Ui`.

pub use crate::font::font_id;
pub use crate::font::install_fonts;
pub use crate::style::apply_theme;
