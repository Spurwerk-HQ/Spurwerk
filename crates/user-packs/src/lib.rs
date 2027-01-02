// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The packs of the user, which are themes and languages: each a folder with a few files, installed
//! from a folder or a ZIP archive (04 §7.6, §7.7).
//!
//! What the files say is the business of the crate that reads the kind of pack. This one knows only
//! names, sizes and places.

pub mod api;
mod archive;
mod error;
mod font;
mod font_search;
mod library;
mod pack;
mod pack_folder;
