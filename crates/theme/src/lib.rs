// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Themes: the typed design tokens and the theme packs that give them values (ADR-0010).
//!
//! View code names tokens and never values. The bundled default theme, Dark, sets every token.

mod alias;
pub mod api;
mod bundled;
mod check;
mod colour;
mod contrast;
mod dark;
mod error;
mod fallback;
mod font;
mod installed;
mod limit;
mod line_pattern;
mod manifest;
mod opposites;
mod pack;
mod print;
mod profile;
#[cfg(test)]
mod profile_tests;
mod setting;
mod size_limits;
mod system_contrast;
mod template;
#[cfg(test)]
mod test_pack;
mod theme;
mod token;
mod token_file;
mod token_settings;
mod value;
