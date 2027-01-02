// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The track plan: its pieces, how they connect, what is drawn beside them and how all of it is
//! edited.
//!
//! A plan never changes on its own. A command looks at the plan and returns an [`api::Edit`], the
//! changes with the state before and after each; applying it changes the plan and applying its
//! reverse undoes that.

pub mod api;

mod annotating;
mod beside;
mod capacity;
mod clipping;
mod closing;
mod connecting;
mod connection;
mod cutting;
mod dimension;
mod drawing;
mod drawing_lines;
mod drawing_look;
mod drawing_object;
mod drawing_path;
mod easing;
mod edit;
mod exchanging;
mod fitting;
mod following;
mod grade;
mod grading;
mod group;
mod heights;
mod layer;
mod lengthening;
mod marker;
mod measured_way;
mod mirroring;
mod moving;
mod note;
mod object;
mod passage;
mod piece;
mod placing;
mod plan;
mod purpose;
mod redrawing;
mod refit;
mod refusal;
mod reshaping;
mod search;
mod side_by_side;
mod sliding;
mod snapping;
mod stand_in;
mod stock;
mod stretch;
mod topology;
mod track_bed;

#[cfg(test)]
mod test_track;
