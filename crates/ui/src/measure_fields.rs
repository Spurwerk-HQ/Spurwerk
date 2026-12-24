// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fields for places, directions and sizes that several forms share.

use std::ops::RangeInclusive;

use eframe::egui::Ui;
use glam::DVec2;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;

use crate::measure_text::MeasureForm;

/// No layout reaches further from its origin.
pub(crate) const FARTHEST: Length = Length::from_millimetres(1_000_000.0);
pub(crate) const SHORTEST_TRACK: Length = Length::from_millimetres(1.0);
pub(crate) const LONGEST_TRACK: Length = Length::from_millimetres(100_000.0);
pub(crate) const SMALLEST_TURN: Angle = Angle::from_degrees(0.1);
const LENGTHS: RangeInclusive<Length> = SHORTEST_TRACK..=LONGEST_TRACK;

/// The labels of both coordinates of a point.
pub(crate) type PointLabels = [MessageId; 2];

pub(crate) const START: PointLabels = [
    MessageId::new("shape-start-x"),
    MessageId::new("shape-start-y"),
];
pub(crate) const END: PointLabels = [MessageId::new("shape-end-x"), MessageId::new("shape-end-y")];
pub(crate) const CENTRE: PointLabels = [
    MessageId::new("shape-centre-x"),
    MessageId::new("shape-centre-y"),
];

pub(crate) fn point(ui: &mut Ui, form: MeasureForm<'_>, [x, y]: PointLabels, point: &mut DVec2) {
    for (label, value) in [(x, &mut point.x), (y, &mut point.y)] {
        let shown = Some(Length::from_millimetres(*value));
        if let Some(typed) = form.show(ui, label, shown, -FARTHEST..=FARTHEST) {
            *value = typed.millimetres();
        }
    }
}

pub(crate) fn pose(ui: &mut Ui, form: MeasureForm<'_>, place: PointLabels, pose: &mut Pose) {
    point(ui, form, place, &mut pose.position);
    let label = MessageId::new("shape-direction");
    direction(ui, form, label, &mut pose.direction);
}

pub(crate) fn direction(ui: &mut Ui, form: MeasureForm<'_>, label: MessageId, value: &mut Angle) {
    let shown = Angle::from_degrees(value.degrees().rem_euclid(Angle::FULL_TURN.degrees()));
    if let Some(typed) = form.show(ui, label, Some(shown), -Angle::FULL_TURN..=Angle::FULL_TURN) {
        *value = typed;
    }
}

pub(crate) fn size(ui: &mut Ui, form: MeasureForm<'_>, label: MessageId, length: &mut Length) {
    if let Some(typed) = form.show(ui, label, Some(*length), LENGTHS) {
        *length = typed;
    }
}
