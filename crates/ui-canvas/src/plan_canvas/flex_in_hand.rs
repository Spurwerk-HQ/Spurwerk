// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Laying the flex track in hand: its start, then its end (R-TRK-5, design system 14 §3).

use std::sync::Arc;

use eframe::egui::Response;
use eframe::egui::Ui;
use spwk_geometry::api::Bounds;
use spwk_project::api::Command;

use super::PlanRequest;
use super::PlanView;
use super::feedback;
use crate::camera::Camera;
use crate::drawn_plan::half_width;
use crate::gesture::Snapping;
use crate::hand::Hand;
use crate::laying::Laying;
use crate::marks::Marks;

/// Fixes the start of the flex track, or lays it where its start is fixed already. Track that
/// cannot be laid stays in hand, where its label says why.
pub(super) fn lay(hand: &mut Hand, view: PlanView<'_>, snapping: Snapping) -> Option<PlanRequest> {
    let plan = view.project.track();
    let Some(laying) = hand.laying() else {
        hand.begin(plan, snapping);
        return None;
    };
    let minimum = view.project.settings().minimum_radius();
    let drawn = laying.drawn(plan, snapping, minimum).ok()?;
    hand.go_on_behind(&drawn);
    Some(PlanRequest::Edit(Command::PlaceFlex {
        article: Arc::clone(hand.article()),
        curve: drawn.curve,
        layer: view.layer?,
    }))
}

/// The part of the plan that the track takes, or the place of its end where none can be laid.
pub(super) fn extent(laying: Laying, view: PlanView<'_>, snapping: Snapping) -> Option<Bounds> {
    let minimum = view.project.settings().minimum_radius();
    let drawn = laying.drawn(view.project.track(), snapping, minimum);
    drawn.map_or_else(
        |_| Bounds::around([laying.end()]),
        |drawn| Some(drawn.curve.bounds()),
    )
}

/// Draws the track with what its ends join and says how long and tight it is, or why there is
/// none.
pub(super) fn paint(
    ui: &Ui,
    (hand, laying): (&Hand, Laying),
    view: PlanView<'_>,
    response: &Response,
    marks: &Marks<'_>,
) {
    let camera: Camera = marks.camera;
    let snapping = feedback::snapping(ui, view, camera);
    let track = view.project.track();
    let minimum = view.project.settings().minimum_radius();
    let (end, text) = match laying.drawn(track, snapping, minimum) {
        Ok(drawn) => {
            let half_width = half_width(Some(hand.article().track.gauge));
            marks.outline_of_curve(&drawn.curve, half_width);
            for end in [drawn.start, drawn.end].into_iter().flatten() {
                if let Some(end) = track.endpoint(end) {
                    marks.snap_ring(end.position);
                }
            }
            let end = drawn.curve.end().position;
            (end, feedback::drawn_text(&drawn, view))
        }
        Err(reason) => (laying.end(), feedback::undrawn_text(reason, view)),
    };
    super::in_hand::tell(ui, response, marks, end, &text);
}
