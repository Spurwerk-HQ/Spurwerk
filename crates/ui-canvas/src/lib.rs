// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The 2D plan of the layout: retained drawing on the graphics device, level of detail, a spatial
//! index, navigation and selection (04 §7.2, R-NF-1).

mod annotation_lines;
mod annotation_marks;
mod annotations;
pub mod api;
mod area_mesh;
mod bytes;
mod camera;
mod dashes;
mod detail;
mod drawn_plan;
mod figure;
mod finding_text;
mod gesture;
mod glide;
mod gpu;
mod grade_text;
mod grid;
mod grid_view;
mod hand;
mod height_marks;
mod keyboard;
mod laying;
mod line_mesh;
mod look;
#[cfg(test)]
#[cfg(windows)]
mod looks;
mod markers;
mod marks;
mod measurement;
mod measurement_marks;
mod navigation;
mod nodes;
mod object_name;
mod painting;
mod piece_mesh;
mod piece_name;
mod pipelines;
mod placeholders;
mod plan_canvas;
mod points_left;
mod selection;
#[cfg(test)]
mod test_plan;
mod tile;
mod tool;
mod track_course;
mod track_dashes;
mod view_points;
