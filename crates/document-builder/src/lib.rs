// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Builds the documents that a user prints from a Project (R-IO-12).
//!
//! Texts are message IDs or the user's own words, so that a document is built once and set in any
//! language.

pub mod api;

mod annotation_drawing;
mod layer_tag;
mod legend;
mod listed_documents;
mod note_picture;
mod part_costs;
mod part_text;
mod parts_document;
mod plan_document;
mod plan_drawing;
mod plan_parts;
mod plan_scale;
mod request;
mod room;
mod sheet;
mod shown_drawing;
mod shown_plan;
#[cfg(test)]
mod test_project;
mod tiling;
