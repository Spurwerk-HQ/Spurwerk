// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The numbers that tell layers apart without colour (design system 17 §4).

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use glam::DVec2;
use spwk_document::api::Anchor;
use spwk_document::api::Ink;
use spwk_document::api::Label;
use spwk_document::api::Shape;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingShape;
use spwk_track::api::Figure;
use spwk_track::api::TrackPlan;

use crate::sheet::Sheet;
use crate::sheet::frame;
use crate::sheet::on_paper;
use crate::shown_plan::ShownPiece;
use crate::shown_plan::ShownPlan;

// All lengths are millimetres on the paper.

/// Half the height of the frame around a number.
const HALF_HEIGHT: f64 = 1.5;
/// Half the width that the frame has beside the digits, and what each digit adds.
const HALF_EDGE: f64 = 0.7;
const HALF_DIGIT: f64 = 0.8;
/// From the middle of a digit to its baseline.
const BASELINE: f64 = 1.0;
/// Between the track and the frame.
const GAP: f64 = 1.0;

impl ShownPlan<'_> {
    /// The number of a layer, or `None` if a single layer needs none.
    pub(crate) fn layer_number(&self, layer: ObjectId) -> Option<usize> {
        if self.layers.len() < 2 {
            return None;
        }
        let place = self.layers.keys().position(|one| *one == layer)?;
        Some(place + 1)
    }
}

impl Sheet {
    /// The number of its layer at every connected run of track and at every drawn line in its
    /// colour.
    pub(crate) fn layer_tags(
        &self,
        project: &Project,
        shown: &ShownPlan<'_>,
        shapes: &mut Vec<Shape>,
    ) {
        if shown.layers.len() < 2 {
            return;
        }
        for (piece, middle) in self.longest_of_runs(project.track(), shown) {
            if let Some(number) = shown.layer_number(piece) {
                shapes.extend(tag(middle, number));
            }
        }
        for drawing in &shown.drawings {
            if !drawing.figures().any(has_ink_of_layer) {
                continue;
            }
            let corner = drawing.shape.bounds().least();
            if let Some(number) = shown.layer_number(drawing.layer) {
                let below = DVec2::new(half_width(number), HALF_HEIGHT + GAP);
                shapes.extend(tag(self.place(corner) + below, number));
            }
        }
    }

    /// The layer of each run and the place beside the longest of its pieces whose middle is seen.
    fn longest_of_runs(&self, plan: &TrackPlan, shown: &ShownPlan<'_>) -> Vec<(ObjectId, DVec2)> {
        let pieces: BTreeMap<_, _> = shown
            .pieces
            .iter()
            .map(|shown| (shown.piece.id, shown))
            .collect();
        let mut left: BTreeSet<ObjectId> = pieces.keys().copied().collect();
        let mut longest = Vec::new();
        while let Some(first) = left.pop_first() {
            let mut open = vec![first];
            let mut best: Option<(f64, &ShownPiece<'_>, DVec2)> = None;
            while let Some(shown) = open.pop().and_then(|id| pieces.get(&id)) {
                let length = main_length(shown);
                if best.is_none_or(|(most, ..)| length > most)
                    && let Some(at) = self.beside(shown)
                {
                    best = Some((length, shown, at));
                }
                let partners = plan.connections_of(shown.piece.id);
                let partners = partners.map(|(_, partner)| partner.piece);
                let same_layer = partners.filter(|id| {
                    let partner = pieces.get(id);
                    partner.is_some_and(|one| one.piece.layer == shown.piece.layer)
                });
                open.extend(same_layer.filter(|id| left.remove(id)));
            }
            longest.extend(best.map(|(_, shown, at)| (shown.piece.layer, at)));
        }
        longest
    }

    /// The middle of the frame beside the middle of a piece, across from its article number.
    fn beside(&self, shown: &ShownPiece<'_>) -> Option<DVec2> {
        let curve = shown.curves.first()?;
        let middle = curve.pose_at(Length::from_millimetres(curve.length().millimetres() / 2.0));
        if !self.shows(middle.position) {
            return None;
        }
        let across = on_paper(middle.left());
        let across = if across.y > 0.0 { across } else { -across };
        Some(self.place(middle.position) + across * (GAP + 2.0 * HALF_HEIGHT))
    }
}

/// Whether the lines of `figure` are in the colour of its layer.
const fn has_ink_of_layer(figure: Figure<'_>) -> bool {
    let has_lines = match figure.shape {
        DrawingShape::Line(_)
        | DrawingShape::Rectangle(_)
        | DrawingShape::Ellipse(_)
        | DrawingShape::Path(_) => true,
        DrawingShape::Dimension(_)
        | DrawingShape::Text(_)
        | DrawingShape::Note(_)
        | DrawingShape::Marker(_)
        | DrawingShape::Group(_) => false,
    };
    has_lines && figure.look.colour.is_none() && !figure.purpose.is_benchwork()
}

fn main_length(shown: &ShownPiece<'_>) -> f64 {
    let curve = shown.curves.first();
    curve.map_or(0.0, |curve| curve.length().millimetres())
}

/// `number` in a frame around `middle`.
pub(crate) fn tag(middle: DVec2, number: usize) -> [Shape; 2] {
    let half = DVec2::new(half_width(number), HALF_HEIGHT);
    let baseline = middle + DVec2::Y * BASELINE;
    let digits = Text::Plain(number.to_string());
    let label = Label::new(baseline, Anchor::Middle, digits, Ink::Primary);
    [
        frame(middle - half, middle + half, Ink::Primary),
        Shape::Label(label),
    ]
}

pub(crate) fn half_width(number: usize) -> f64 {
    let digits = number.checked_ilog10().unwrap_or_default() + 1;
    HALF_EDGE + HALF_DIGIT * f64::from(digits)
}
