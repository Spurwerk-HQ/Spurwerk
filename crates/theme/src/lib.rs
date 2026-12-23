// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Themes: the typed design tokens and the theme packs that give them values (ADR-0010).
//!
//! View code names tokens and never values. The bundled default theme, Dark, sets every token.

pub mod api;
mod colour;
mod contrast;
mod dark;
mod error;
mod font;
mod installed;
mod limit;
mod pack;
mod setting;
mod theme;
mod token;
mod value;
