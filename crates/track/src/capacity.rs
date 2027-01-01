// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much a plan holds.

use crate::drawing_object::DrawingObject;
use crate::drawing_object::DrawingShape;
use crate::edit::Change;
use crate::edit::Edit;
use crate::plan::TrackPlan;

impl TrackPlan {
    /// The most curves that the ways of all pieces have together.
    pub const MOST_CURVES: usize = 500_000;

    /// The most parts of all drawing objects together: every figure is one, a path as many as it has
    /// curves.
    pub const MOST_DRAWN_PARTS: usize = 500_000;

    /// The most layers.
    pub const MOST_LAYERS: usize = 1_000;

    /// Whether the plan is within its limits after `edit`, or holds no more of anything than before
    /// it.
    #[must_use]
    pub fn has_room_for(&self, edit: &Edit) -> bool {
        let mut curves = Growth::default();
        let mut parts = Growth::default();
        let mut layers = Growth::default();
        for change in edit.changes() {
            match change {
                Change::Piece { before, after, .. } => {
                    curves.add(before.as_ref(), after.as_ref(), |piece| piece.curve_count());
                }
                Change::Drawing { before, after, .. } => {
                    parts.add(before.as_ref(), after.as_ref(), |one| one.part_count());
                }
                Change::Layer { before, after, .. } => {
                    layers.add(before.as_ref(), after.as_ref(), |_| 1);
                }
                Change::Joined(_) | Change::Parted(_) => {}
            }
        }
        curves.fits(|| self.curve_count(), Self::MOST_CURVES)
            && parts.fits(|| self.drawn_part_count(), Self::MOST_DRAWN_PARTS)
            && layers.fits(|| self.layers().len(), Self::MOST_LAYERS)
    }

    pub(crate) fn curve_count(&self) -> usize {
        self.pieces().map(|piece| piece.curve_count()).sum()
    }

    fn drawn_part_count(&self) -> usize {
        self.drawings().map(|drawing| drawing.part_count()).sum()
    }
}

/// What an edit takes out of a plan and puts into it.
#[derive(Clone, Copy, Debug, Default)]
struct Growth {
    gone: usize,
    come: usize,
}

impl Growth {
    fn add<T>(&mut self, before: Option<&T>, after: Option<&T>, count: impl Fn(&T) -> usize) {
        self.gone += before.map_or(0, &count);
        self.come += after.map_or(0, &count);
    }

    /// Whether at most `most` are there after it, or no more than `held` before.
    fn fits(self, held: impl FnOnce() -> usize, most: usize) -> bool {
        self.come <= self.gone || held() + self.come - self.gone <= most
    }
}

impl DrawingObject {
    /// How many parts it has: one for every figure, a path one for each curve.
    pub(crate) fn part_count(&self) -> usize {
        let parts = self.figures().map(|figure| match figure.shape {
            DrawingShape::Path(path) => path.curves().len(),
            DrawingShape::Line(_)
            | DrawingShape::Dimension(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Text(_)
            | DrawingShape::Note(_)
            | DrawingShape::Marker(_)
            | DrawingShape::Group(_) => 1,
        });
        parts.sum()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use glam::DVec2;
    use spwk_catalogue::api::TrackGeometry;
    use spwk_geometry::api::Curve;

    use super::*;
    use crate::drawing_path::DrawingPath;
    use crate::layer::Layer;
    use crate::piece::Piece;
    use crate::refusal::Refusal;
    use crate::test_track::id;
    use crate::test_track::line_of;

    /// So many straights of 1 mm, one after the other.
    fn way(count: usize) -> Vec<Curve> {
        let straight = |index: u32| {
            let [from, to] = [index, index + 1].map(|x| DVec2::new(x.into(), 0.0));
            Curve::between(from, to).unwrap()
        };
        (0..).map(straight).take(count).collect()
    }

    fn edit(changes: impl IntoIterator<Item = Change>) -> Edit {
        let mut edit = Edit::default();
        for change in changes {
            edit.push(change);
        }
        edit
    }

    #[test]
    fn a_plan_has_room_for_so_many_curves() {
        let ways = [(String::new(), vec![way(TrackGeometry::MOST_CURVES)])];
        let shape = Arc::new(TrackGeometry::new(Vec::new(), ways).unwrap());
        let plan = line_of(1);
        let piece = |number: usize| Piece {
            id: id(number as u64),
            geometry: Some(Arc::clone(&shape)),
            ..Piece::clone(plan.pieces().next().unwrap())
        };
        let holding =
            |count| TrackPlan::from_parts(plan.layers().to_vec(), (1..=count).map(piece), []);
        let most = TrackPlan::MOST_CURVES / TrackGeometry::MOST_CURVES;
        let full = holding(most).unwrap();
        assert_eq!(holding(most + 1).err(), Some(Refusal::Full));

        let change = |number, before, after| Change::Piece {
            id: id(number as u64),
            before,
            after,
        };
        let one = Arc::new(piece(most));
        let more = change(most + 1, None, Some(Arc::new(piece(most + 1))));
        assert!(!full.has_room_for(&edit([more.clone()])));
        let same = change(most, Some(Arc::clone(&one)), Some(Arc::clone(&one)));
        assert!(full.has_room_for(&edit([same])));
        let gone = change(most, Some(one), None);
        assert!(full.has_room_for(&edit([gone, more])));
    }

    #[test]
    fn a_plan_has_room_for_so_many_layers() {
        let layer = |number: usize| Layer::new(id(number as u64), String::new());
        let holding = |count| TrackPlan::from_parts((1..=count).map(layer).collect(), [], []);
        let most = TrackPlan::MOST_LAYERS;
        assert_eq!(holding(most + 1).err(), Some(Refusal::Full));
        let full = holding(most).unwrap();
        assert!(!full.has_room_for(&full.put_layer(layer(most + 1))));
        let renamed = Layer::new(id(1), "Yard".to_owned());
        assert!(full.has_room_for(&full.put_layer(renamed)));
        assert!(full.has_room_for(&full.remove_layer(id(1)).unwrap()));
    }

    #[test]
    fn a_plan_has_room_for_so_many_drawn_parts() {
        let plan = line_of(1);
        let path = DrawingPath::new(way(DrawingPath::MOST_CURVES)).unwrap();
        let drawing = |number: usize, shape: DrawingShape| {
            DrawingObject::new(id(number as u64), plan.layers()[0].id, shape.into())
        };
        let long = |number| drawing(number, DrawingShape::Path(path.clone()));
        let numbers = 10..10 + TrackPlan::MOST_DRAWN_PARTS / DrawingPath::MOST_CURVES;
        let next = numbers.end;
        let line = drawing(next, DrawingShape::Line([DVec2::ZERO, DVec2::X]));
        let full = plan.clone().with_drawings(numbers.clone().map(long));
        let full = full.unwrap();
        let more = numbers.map(long).chain([line.clone()]);
        assert_eq!(plan.clone().with_drawings(more).err(), Some(Refusal::Full));

        let last = id(next as u64 - 1);
        let gone = Change::Drawing {
            id: last,
            before: full.drawing(last).cloned(),
            after: None,
        };
        let come = Change::Drawing {
            id: line.id,
            before: None,
            after: Some(Arc::new(line)),
        };
        assert!(!full.has_room_for(&edit([come.clone()])));
        assert!(full.has_room_for(&edit([gone, come])));
    }
}
