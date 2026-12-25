// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Setting heights and what track lies on (R-TRK-7, R-TRK-15).

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::edit::Change;
use crate::edit::Edit;
use crate::object::Object;
use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;
use crate::track_bed::BedChange;

/// The greatest height, above or below zero.
pub const FARTHEST_HEIGHT: Length = Length::from_millimetres(10_000.0);

/// Whether a height makes sense.
#[must_use]
pub fn is_height(height: Length) -> bool {
    height.is_finite() && height.abs() <= FARTHEST_HEIGHT
}

impl TrackPlan {
    /// Sets the height of an endpoint and of the one that is joined to it, or leaves it to the
    /// track around it.
    ///
    /// # Errors
    ///
    /// The refusal says that there is no such endpoint, that one of the two pieces is locked or that
    /// the height is out of range.
    pub fn set_height(&self, end: EndpointRef, height: Option<Length>) -> Result<Edit, Refusal> {
        if !height.is_none_or(is_height) {
            return Err(Refusal::OutOfRange);
        }
        self.endpoint(end).ok_or(Refusal::UnknownEndpoint)?;
        let mut heights: Vec<(ObjectId, Piece)> = Vec::new();
        for end in [Some(end), self.connected(end)].into_iter().flatten() {
            let before = self.editable(end.piece)?;
            // The two ends of a piece can be joined to each other.
            let known = heights.iter().position(|(id, _)| *id == end.piece);
            let place = known.unwrap_or_else(|| {
                heights.push((end.piece, Piece::clone(before)));
                heights.len() - 1
            });
            if let Some((_, after)) = heights.get_mut(place) {
                match height {
                    Some(height) => after.heights.insert(end.index, height),
                    None => after.heights.remove(&end.index),
                };
            }
        }
        self.pieces_changed(heights.into_iter().map(|(_, after)| after))
    }

    /// Changes one property of the beds of track. Drawing objects among `objects` stay as they are.
    ///
    /// # Errors
    ///
    /// The refusal says that an object is unknown or locked.
    pub fn set_bed(
        &self,
        objects: &BTreeSet<ObjectId>,
        change: BedChange,
    ) -> Result<Edit, Refusal> {
        let mut changed = Vec::new();
        for id in objects {
            if let Object::Piece(before) = self.editable_object(*id)? {
                changed.push(Piece {
                    bed: before.bed.with(change),
                    ..Piece::clone(before)
                });
            }
        }
        self.pieces_changed(changed)
    }

    /// The edit that puts `pieces` in the place of those with their IDs, where they differ.
    fn pieces_changed(&self, pieces: impl IntoIterator<Item = Piece>) -> Result<Edit, Refusal> {
        let mut edit = Edit::default();
        for after in pieces {
            let before = self.piece(after.id).ok_or(Refusal::UnknownPiece)?;
            if **before != after {
                edit.push(Change::Piece {
                    id: after.id,
                    before: Some(Arc::clone(before)),
                    after: Some(Arc::new(after)),
                });
            }
        }
        Ok(edit)
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_catalogue::api::EndpointIndex;
    use spwk_geometry::api::Placement;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::cutting::Cutting;
    use crate::test_track::after;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::mm;
    use crate::track_bed::Cover;
    use crate::track_bed::Support;
    use crate::track_bed::TrackBed;

    fn end(piece: u64, index: usize) -> EndpointRef {
        EndpointRef {
            piece: id(piece),
            index: EndpointIndex(index),
        }
    }

    #[test]
    fn a_height_holds_for_both_ends_of_a_joint() {
        let before = line_of(2);
        let edit = before.set_height(end(1, 1), Some(mm(30.0))).unwrap();
        let plan = after(&before, &edit);
        for place in [end(1, 1), end(2, 0)] {
            let piece = plan.piece(place.piece).unwrap();
            assert_eq!(piece.heights.get(&place.index), Some(&mm(30.0)));
        }
        assert_eq!(after(&plan, &edit.reversed()), before);
        let cleared = after(&plan, &plan.set_height(end(2, 0), None).unwrap());
        assert_eq!(cleared, before);
    }

    #[test]
    fn a_height_out_of_range_or_of_no_end_is_refused() {
        let plan = line_of(1);
        for height in [f64::NAN, f64::INFINITY, 10_001.0, -10_001.0] {
            let refused = plan.set_height(end(1, 0), Some(mm(height)));
            assert_eq!(refused, Err(Refusal::OutOfRange), "{height}");
        }
        let refused = plan.set_height(end(1, 2), Some(mm(0.0)));
        assert_eq!(refused, Err(Refusal::UnknownEndpoint));
    }

    #[test]
    fn a_locked_neighbour_keeps_the_height_of_the_joint() {
        let plan = line_of(2);
        let lock = plan.set_locked(&BTreeSet::from([id(2)]), true).unwrap();
        let plan = after(&plan, &lock);
        let refused = plan.set_height(end(1, 1), Some(mm(30.0)));
        assert_eq!(refused, Err(Refusal::Locked));
        assert!(plan.set_height(end(1, 0), Some(mm(30.0))).is_ok());
    }

    /// A line of two pieces that rises from 0 to 20 mm.
    fn ramp() -> TrackPlan {
        let plan = line_of(2);
        let plan = after(&plan, &plan.set_height(end(1, 0), Some(mm(0.0))).unwrap());
        after(&plan, &plan.set_height(end(2, 1), Some(mm(20.0))).unwrap())
    }

    fn set_heights(plan: &TrackPlan) -> Vec<(u64, usize, f64)> {
        let pieces = plan.pieces().flat_map(|piece| {
            let heights = piece.heights.iter();
            heights.map(|(end, height)| (piece.id.number(), end.0, height.millimetres()))
        });
        pieces.collect()
    }

    #[test]
    fn a_cut_leaves_the_heights_at_the_outer_ends() {
        let plan = ramp();
        let point = DVec2::new(150.0, 0.0);
        let cut = plan.split(id(2), point, id(3), Cutting::LooseTrack);
        let cut = after(&plan, &cut.unwrap());
        assert_eq!(set_heights(&cut), [(1, 0, 0.0), (3, 1, 20.0)]);
        let merged = after(&cut, &cut.merge(end(2, 1)).unwrap());
        assert_eq!(set_heights(&merged), [(1, 0, 0.0), (2, 1, 20.0)]);
        // The other way round, the piece begins at its joint with the first.
        let merged = after(&plan, &plan.merge(end(2, 0)).unwrap());
        assert_eq!(set_heights(&merged), [(2, 0, 20.0), (2, 1, 0.0)]);
    }

    #[test]
    fn a_copy_keeps_its_heights() {
        let plan = ramp();
        let copied = plan.clipping(&BTreeSet::from([id(1), id(2)])).unwrap();
        let aside = Placement::new(DVec2::new(0.0, 500.0), Angle::ZERO);
        let layer = plan.layers()[0].id;
        let pasted = plan.paste(&copied, aside, layer, id(3), Tolerance::default());
        let heights = set_heights(&after(&plan, &pasted.unwrap()));
        assert_eq!(heights[2..], [(3, 0, 0.0), (4, 1, 20.0)]);
    }

    #[test]
    fn track_gets_another_bed() {
        let plan = line_of(3);
        let bed = TrackBed {
            cover: Cover::Hidden,
            support: Support::Bridge,
            ..TrackBed::default()
        };
        let bridge = BedChange::Support(Support::Bridge);
        let hidden = BedChange::Cover(Cover::Hidden);
        let both = BTreeSet::from([id(1), id(2)]);
        let laid = after(&plan, &plan.set_bed(&both, bridge).unwrap());
        let laid = after(&laid, &laid.set_bed(&both, hidden).unwrap());
        let beds = laid.pieces().map(|piece| piece.bed);
        assert_eq!(beds.collect::<Vec<_>>(), [bed, bed, TrackBed::default()]);
        assert!(laid.set_bed(&both, bridge).unwrap().is_empty());
    }
}
