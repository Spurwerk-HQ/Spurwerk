// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Dimension lines follow the track that they measure (R-TRK-12).

use std::collections::BTreeSet;
use std::sync::Arc;

use glam::DVec2;
use spwk_shared_kernel::api::ObjectId;

use crate::annotating::redrawn;
use crate::dimension::Anchor;
use crate::dimension::AnchorPlace;
use crate::dimension::Dimension;
use crate::drawing_object::DrawingObject;
use crate::drawing_object::DrawingShape;
use crate::edit::Change;
use crate::edit::Edit;
use crate::measured_way::BESIDE;
use crate::piece::Piece;
use crate::plan::TrackPlan;

/// What an edit means for the points of a dimension line.
struct Touched {
    /// The pieces that came, went or changed.
    pieces: BTreeSet<ObjectId>,
    /// The drawing objects that did.
    drawings: BTreeSet<ObjectId>,
    /// The endpoints of the pieces that came or went.
    ends: Vec<DVec2>,
}

/// Who gave a point its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placed {
    /// The user, just now.
    ByUser,
    /// An earlier edit.
    Before,
}

impl TrackPlan {
    /// `edit` of this plan, after which the dimension lines measure the same places of the track
    /// again. A point that the user puts on track holds on to it, and one that is moved away or
    /// loses its piece lets go.
    #[must_use]
    pub fn followed(&self, mut edit: Edit) -> Edit {
        let changed = edit.changes().iter().filter_map(|change| match change {
            Change::Drawing { after, .. } => after.as_ref(),
            Change::Piece { .. } | Change::Joined(_) | Change::Parted(_) | Change::Layer { .. } => {
                None
            }
        });
        if !self.drawings().chain(changed).any(is_dimension) {
            return edit;
        }
        let touched = Touched::by(&edit);
        let mut plan = self.clone();
        plan.apply(&edit);
        for drawing in plan.drawings() {
            if let DrawingShape::Dimension(dimension) = &drawing.shape {
                let followed = plan.measured_again(drawing.id, *dimension, &touched);
                let shape = DrawingShape::Dimension(followed);
                if followed != *dimension && shape.is_valid() {
                    let after = DrawingObject {
                        shape,
                        ..DrawingObject::clone(drawing)
                    };
                    edit.push(redrawn(drawing, after));
                }
            }
        }
        edit
    }

    fn measured_again(&self, id: ObjectId, dimension: Dimension, touched: &Touched) -> Dimension {
        let by = if touched.drawings.contains(&id) {
            Placed::ByUser
        } else {
            Placed::Before
        };
        let mut followed = dimension;
        let points = followed.ends.iter_mut().zip(&mut followed.anchors);
        for (end, anchor) in points {
            let is_measured = anchor.is_some_and(|one| touched.pieces.contains(&one.piece));
            if by == Placed::ByUser || is_measured {
                (*end, *anchor) = self.held(*end, *anchor, by, touched);
            }
        }
        followed
    }

    /// Where the point at `at` with this anchor lies after an edit, and what it holds on to then.
    fn held(
        &self,
        at: DVec2,
        anchor: Option<Anchor>,
        by: Placed,
        touched: &Touched,
    ) -> (DVec2, Option<Anchor>) {
        let piece = anchor.and_then(|anchor| self.piece(anchor.piece));
        if piece.is_some_and(|piece| piece.geometry.is_none()) {
            return (at, anchor);
        }
        let place = anchor
            .zip(piece)
            .map(|(anchor, piece)| place(piece, anchor));
        // Cutting and joining give the end of a piece another place, though the track lies still.
        let is_joint = touched.ends.iter().any(|end| is_at(*end, at));
        match place {
            Some(Place::On(place)) if is_at(place, at) => return (place, anchor),
            Some(Place::On(place)) if by == Placed::Before && !is_joint => return (place, anchor),
            Some(_) | None => {}
        }
        if let Some(anchor) = self.anchor_at(at) {
            return (at, Some(anchor));
        }
        match place {
            Some(Place::On(place)) if by == Placed::Before => (place, anchor),
            Some(Place::Beside(place)) if by == Placed::Before => (place, self.anchor_at(place)),
            Some(_) | None => (at, None),
        }
    }

    /// The track of a visible layer at `point`: an endpoint before the middle of a piece, and the
    /// newest piece of several.
    fn anchor_at(&self, point: DVec2) -> Option<Anchor> {
        let is_shown = |piece: &&Arc<Piece>| {
            let layer = self.layer(piece.layer);
            layer.is_some_and(|layer| layer.is_visible)
        };
        let mut within = None;
        for piece in self.pieces().filter(is_shown).rev() {
            let hold = |place| {
                let piece = piece.id;
                Anchor { piece, place }
            };
            let mut ends = piece.endpoints();
            if let Some((index, _)) = ends.find(|(_, end)| is_at(end.position, point)) {
                return Some(hold(AnchorPlace::End(index)));
            }
            if within.is_none() && nearest(piece, point).is_some_and(|near| is_at(near, point)) {
                let place = piece.placement.inverse().point(point);
                within = Some(hold(AnchorPlace::Within(place)));
            }
        }
        within
    }
}

impl Touched {
    fn by(edit: &Edit) -> Self {
        let mut touched = Self {
            pieces: BTreeSet::new(),
            drawings: BTreeSet::new(),
            ends: Vec::new(),
        };
        for change in edit.changes() {
            match change {
                Change::Piece { id, before, after } => {
                    touched.pieces.insert(*id);
                    if let (Some(piece), None) | (None, Some(piece)) = (before, after) {
                        let ends = piece.endpoints().map(|(_, end)| end.position);
                        touched.ends.extend(ends);
                    }
                }
                Change::Drawing { id, .. } => {
                    touched.drawings.insert(*id);
                }
                Change::Joined(_) | Change::Parted(_) | Change::Layer { .. } => {}
            }
        }
        touched
    }
}

/// Where an anchor holds.
#[derive(Clone, Copy)]
enum Place {
    On(DVec2),
    /// The curve lies elsewhere now; this is its nearest point.
    Beside(DVec2),
}

fn place(piece: &Piece, anchor: Anchor) -> Place {
    let origin = piece.placement.offset();
    match anchor.place {
        AnchorPlace::End(index) => match piece.endpoint(index) {
            Some(end) => Place::On(end.position),
            None => Place::Beside(origin),
        },
        AnchorPlace::Within(within) => {
            let point = piece.placement.point(within);
            match nearest(piece, point) {
                Some(near) if is_at(near, point) => Place::On(point),
                near => Place::Beside(near.unwrap_or(origin)),
            }
        }
    }
}

/// The point on the track of `piece` that lies nearest to `point`.
fn nearest(piece: &Piece, point: DVec2) -> Option<DVec2> {
    let curves = piece.curves();
    let nearest = curves.iter().map(|curve| curve.nearest(point));
    let nearest = nearest.min_by(|one, other| one.distance.total_cmp(&other.distance))?;
    Some(nearest.pose.position)
}

fn is_at(one: DVec2, other: DVec2) -> bool {
    one.distance(other) <= BESIDE
}

fn is_dimension(drawing: &Arc<DrawingObject>) -> bool {
    matches!(drawing.shape, DrawingShape::Dimension(_))
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Placement;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::cutting::Cutting;
    use crate::test_track::after;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::mm;

    /// Four straights of 100 mm from the origin and a dimension line with the ID 9.
    fn measured(ends: [f64; 2]) -> TrackPlan {
        let plan = line_of(4);
        let shape = DrawingShape::Dimension(Dimension {
            ends: ends.map(|x| DVec2::new(x, 0.0)),
            anchors: [None; 2],
            offset: mm(20.0),
            text_size: mm(5.0),
        });
        let edit = plan.annotate([shape], plan.layers()[0].id, id(9)).unwrap();
        followed(&plan, edit)
    }

    fn followed(plan: &TrackPlan, edit: Edit) -> TrackPlan {
        let edit = plan.followed(edit);
        let next = after(plan, &edit);
        assert_eq!(after(&next, &edit.reversed()), *plan);
        next
    }

    fn moved(plan: &TrackPlan, objects: &[ObjectId], movement: Placement) -> Edit {
        let objects = objects.iter().copied().collect();
        let edit = plan.move_pieces(&objects, movement, Tolerance::default());
        edit.unwrap()
    }

    fn dimension(plan: &TrackPlan) -> Dimension {
        let DrawingShape::Dimension(dimension) = plan.drawing(id(9)).unwrap().shape else {
            panic!("no dimension line");
        };
        dimension
    }

    fn anchored(plan: &TrackPlan) -> [Option<ObjectId>; 2] {
        let anchors = dimension(plan).anchors;
        anchors.map(|anchor| anchor.map(|anchor| anchor.piece))
    }

    fn assert_ends(plan: &TrackPlan, ends: [(f64, f64); 2]) {
        let found = dimension(plan).ends;
        for (found, end) in found.into_iter().zip(ends) {
            assert!(found.distance(end.into()) < 1e-6, "{found} is not {end:?}");
        }
    }

    #[test]
    fn the_ends_go_where_their_track_goes() {
        let plan = measured([50.0, 400.0]);
        assert_eq!(anchored(&plan), [Some(id(1)), Some(id(4))]);
        let movement = Placement::new(DVec2::new(0.0, 30.0), Angle::ZERO);
        let edit = moved(&plan, &[id(4)], movement);
        let plan = followed(&plan, edit);
        assert_ends(&plan, [(50.0, 0.0), (400.0, 30.0)]);
        let turn = Placement::turning(DVec2::ZERO, Angle::QUARTER_TURN);
        let edit = moved(&plan, &[id(1)], turn);
        assert_ends(&followed(&plan, edit), [(0.0, 50.0), (400.0, 30.0)]);
    }

    #[test]
    fn a_dimension_line_lets_go_of_track_that_it_leaves() {
        let plan = measured([50.0, 400.0]);
        let movement = Placement::new(DVec2::new(0.0, 30.0), Angle::ZERO);
        let all = [id(1), id(4), id(9)];
        let together = followed(&plan, moved(&plan, &all, movement));
        assert_eq!(anchored(&together), [Some(id(1)), Some(id(4))]);
        let alone = followed(&plan, moved(&plan, &[id(9)], movement));
        assert_eq!(anchored(&alone), [None, None]);
        assert_ends(&alone, [(50.0, 30.0), (400.0, 30.0)]);
        let back = plan.redraw(id(9), plan.drawing(id(9)).unwrap().shape.clone());
        assert!(back.unwrap().is_empty());
    }

    #[test]
    fn a_joint_is_measured_until_the_last_piece_there_is_gone() {
        let plan = measured([0.0, 200.0]);
        let [_, Some(held)] = anchored(&plan) else {
            panic!("the end does not follow");
        };
        let plan = followed(&plan, plan.remove(&[held].into()).unwrap());
        let [_, Some(other)] = anchored(&plan) else {
            panic!("the end does not follow the other piece");
        };
        assert_ne!(held, other);
        let plan = followed(&plan, plan.remove(&[other].into()).unwrap());
        assert_eq!(anchored(&plan), [Some(id(1)), None]);
        assert_ends(&plan, [(0.0, 0.0), (200.0, 0.0)]);
    }

    #[test]
    fn cutting_track_moves_no_end() {
        let plan = measured([50.0, 100.0]);
        let place = DVec2::new(20.0, 0.0);
        let edit = plan.split(id(1), place, id(10), Cutting::AnyTrack).unwrap();
        let cut = followed(&plan, edit);
        assert_ends(&cut, [(50.0, 0.0), (100.0, 0.0)]);
        assert!(anchored(&cut).iter().all(Option::is_some));
    }
}
