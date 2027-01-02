// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.
//!
//! The crates of the UI share egui's types, since the canvas draws into an egui `Ui`.

use eframe::egui_wgpu::RenderState;

use crate::gpu::PlanGpu;

pub use crate::area_mesh::AreaMesh;
pub use crate::camera::Zoom;
pub use crate::dashes::dashes;
pub use crate::figure::Figure;
pub use crate::finding_text::finding_pieces;
pub use crate::finding_text::finding_text;
pub use crate::finding_text::severity_name;
pub use crate::grade_text::grade_in_words;
pub use crate::grid_view::GridDots;
pub use crate::grid_view::GridSnap;
pub use crate::grid_view::GridView;
pub use crate::hand::turn_step;
pub use crate::measurement::Instrument;
pub use crate::navigation::Wheel;
pub use crate::object_name::ObjectOrder;
pub use crate::object_name::object_name;
pub use crate::object_name::object_state;
pub use crate::plan_canvas::PlanAccess;
pub use crate::plan_canvas::PlanCanvas;
pub use crate::plan_canvas::PlanPlace;
pub use crate::plan_canvas::PlanRequest;
pub use crate::plan_canvas::PlanView;
pub use crate::selection::Selection;
pub use crate::tool::Tool;

/// Prepares the graphics device for the plan. Without it the canvas stays empty.
pub fn install(state: &RenderState) {
    let gpu = PlanGpu::new(state);
    state.renderer.write().callback_resources.insert(gpu);
}
