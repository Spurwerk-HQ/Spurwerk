// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The 2D plan of the layout: retained drawing on the graphics device, level of detail, a spatial
//! index, navigation and selection (04 §7.2, R-NF-1).

pub mod api;
mod bytes;
mod camera;
mod detail;
mod drawn_plan;
mod finding_text;
mod gesture;
mod glide;
mod gpu;
mod grid;
mod hand;
mod keyboard;
mod line_mesh;
mod look;
#[cfg(test)]
#[cfg(windows)]
mod looks;
mod markers;
mod marks;
mod navigation;
mod nodes;
mod painting;
mod piece_name;
mod pipelines;
mod plan_canvas;
mod selection;
#[cfg(test)]
mod test_plan;
mod tile;
mod tool;
