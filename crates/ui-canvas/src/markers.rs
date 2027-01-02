// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The markers of the findings on the plan (design system 14 §5).

use std::collections::HashSet;

use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Vec2;
use spwk_plan_check::api::Finding;
use spwk_plan_check::api::Severity;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Status;
use spwk_ui_kit::api::paint_status;

use crate::camera::Camera;

/// The marker of one finding in view.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Marker {
    /// The place of the finding in the list of all.
    pub(crate) finding: usize,
    pub(crate) severity: Severity,
    pub(crate) rect: Rect,
}

/// The markers in view, the worst first.
///
/// Where several would cover each other, only the worst has one; a closer look parts them.
pub(crate) fn in_view(findings: &[Finding], kit: &Kit, camera: Camera, view: Rect) -> Vec<Marker> {
    let size = kit.length(LengthToken::SizeIconSmall);
    let mut taken = HashSet::new();
    let markers = findings.iter().enumerate().filter_map(|(index, finding)| {
        let centre = camera.to_screen(finding.place, view);
        let rect = Rect::from_center_size(centre, Vec2::splat(size));
        let is_shown = view.intersects(rect) && taken.insert(cell(finding, camera, size));
        is_shown.then_some(Marker {
            finding: index,
            severity: finding.severity,
            rect,
        })
    });
    markers.collect()
}

/// The square of the plan, as large as a marker, that holds the finding. It stays the same while the
/// plan is moved.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a place beyond the range shares the outermost square"
)]
fn cell(finding: &Finding, camera: Camera, size: f32) -> (i64, i64) {
    let cell = (finding.place / camera.reach(size)).floor();
    (cell.x as i64, cell.y as i64)
}

/// The finding whose marker lies under `at`.
pub(crate) fn finding_at(markers: &[Marker], at: Pos2) -> Option<usize> {
    let marker = markers.iter().find(|marker| marker.rect.contains(at))?;
    Some(marker.finding)
}

/// Draws `markers` with the worst on top.
pub(crate) fn paint(markers: &[Marker], painter: &Painter, kit: &Kit) {
    for marker in markers.iter().rev() {
        let status = match marker.severity {
            Severity::Error => Status::Error,
            Severity::Warning => Status::Warning,
            Severity::Note => Status::Information,
        };
        paint_status(painter, kit, marker.rect.center(), status);
    }
}
