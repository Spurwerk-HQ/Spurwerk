// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a document says, without a word about PDF, SVG or the screen (ADR-0013 rule 5).
//!
//! Every output lays out the same [`Document`](api::Document), so that a preview shows what is
//! printed and a file carries the structure that a screen reader needs.

pub mod api;

mod document;
mod drawing;
mod export_check;
mod legend;
mod page;
mod picture;
mod pixel_density;
mod table;
mod text;
