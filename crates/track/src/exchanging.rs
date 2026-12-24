// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Giving placed articles the shape of another version (R-LIB-6).

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::TrackGeometry;

use crate::connecting::Tolerance;
use crate::connection::Connection;
use crate::edit::Change;
use crate::edit::Edit;
use crate::piece::Piece;
use crate::piece::Source;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

/// The shapes that articles are to have.
pub type ArticleShapes = BTreeMap<ArticleId, Arc<TrackGeometry>>;

impl TrackPlan {
    /// Gives the pieces of articles other shapes. Every piece stays where it is, and joints whose
    /// ends no longer meet come apart. Flexible and cut track keeps the shape that it got here.
    ///
    /// # Errors
    ///
    /// The refusal says that a piece that would change is locked.
    pub fn exchange(&self, shapes: &ArticleShapes, tolerance: Tolerance) -> Result<Edit, Refusal> {
        let edit = self.exchanged(shapes, tolerance);
        for change in edit.changes() {
            if let Change::Piece { id, .. } = change {
                self.editable(*id)?;
            }
        }
        Ok(edit)
    }

    /// The joints that [`exchange`](Self::exchange) would take apart.
    #[must_use]
    pub fn parted_by_exchange(
        &self,
        shapes: &ArticleShapes,
        tolerance: Tolerance,
    ) -> Vec<Connection> {
        let edit = self.exchanged(shapes, tolerance);
        let parted = edit.changes().iter().filter_map(|change| match change {
            Change::Parted(connection) => Some(*connection),
            Change::Piece { .. }
            | Change::Drawing { .. }
            | Change::Joined(_)
            | Change::Layer { .. } => None,
        });
        parted.collect()
    }

    fn exchanged(&self, shapes: &ArticleShapes, tolerance: Tolerance) -> Edit {
        let mut pieces = Edit::default();
        for before in self.pieces() {
            let Source::Article(article) = before.source else {
                continue;
            };
            let Some(shape) = shapes.get(&article) else {
                continue;
            };
            if before.geometry.as_ref() != Some(shape) {
                let after = Piece {
                    geometry: Some(Arc::clone(shape)),
                    ..Piece::clone(before)
                };
                pieces.push(Change::Piece {
                    id: before.id,
                    before: Some(Arc::clone(before)),
                    after: Some(Arc::new(after)),
                });
            }
        }
        let mut after = self.clone();
        after.apply(&pieces);
        let mut edit = Edit::default();
        for connection in self.connections() {
            if !after.keeps(connection, self, tolerance) {
                edit.push(Change::Parted(connection));
            }
        }
        edit.append(pieces);
        edit
    }

    /// Whether `connection` of the plan `before` holds here too.
    fn keeps(&self, connection: Connection, before: &Self, tolerance: Tolerance) -> bool {
        let ends = connection.ends();
        if ends
            .iter()
            .all(|end| self.endpoint(*end) == before.endpoint(*end))
        {
            return true;
        }
        let is_shapeless = |piece| self.piece(piece).is_some_and(|one| one.geometry.is_none());
        match ends.map(|end| self.endpoint(end)) {
            [Some(one), Some(other)] => tolerance.joins(one, other),
            // Where a piece without a known shape ends is unknown, so its joint stays.
            [Some(_), None] => is_shapeless(ends[1].piece),
            [None, Some(_)] => is_shapeless(ends[0].piece),
            [None, None] => ends.iter().all(|end| is_shapeless(end.piece)),
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_geometry::api::Curve;
    use spwk_geometry::api::Placement;
    use spwk_geometry::api::Pose;
    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::Length;

    use super::*;
    use crate::cutting;
    use crate::test_track::id;
    use crate::test_track::line_of;

    fn straight(length: f64) -> Arc<TrackGeometry> {
        let length = Length::from_millimetres(length);
        let curve = Curve::straight(Pose::default(), length).unwrap();
        Arc::new(cutting::of_way(vec![curve]).unwrap())
    }

    fn article() -> ArticleId {
        ArticleId::from_random([5; 16])
    }

    /// A line of joined straights of one article, 100 mm each.
    fn articles(count: u32) -> TrackPlan {
        let line = line_of(count);
        let pieces = line.pieces().zip(0..).map(|(piece, place)| Piece {
            source: Source::Article(article()),
            geometry: Some(straight(100.0)),
            placement: Placement::new(DVec2::new(100.0 * f64::from(place), 0.0), Angle::ZERO),
            ..Piece::clone(piece)
        });
        TrackPlan::from_parts(line.layers().to_vec(), pieces, line.connections()).unwrap()
    }

    #[test]
    fn a_new_shape_takes_apart_only_joints_that_it_no_longer_meets() {
        let plan = articles(3);
        let nearly = ArticleShapes::from([(article(), straight(100.2))]);
        let tolerance = Tolerance::default();
        assert_eq!(plan.parted_by_exchange(&nearly, tolerance), []);

        let shorter = ArticleShapes::from([(article(), straight(90.0))]);
        assert_eq!(plan.parted_by_exchange(&shorter, tolerance).len(), 2);
        let edit = plan.exchange(&shorter, tolerance).unwrap();
        let mut changed = plan.clone();
        changed.apply(&edit);
        assert_eq!(changed.connections().count(), 0);
        let placements = |plan: &TrackPlan| -> Vec<_> {
            let pieces = plan.pieces();
            pieces.map(|piece| piece.placement).collect()
        };
        assert_eq!(placements(&changed), placements(&plan));
        changed.apply(&edit.reversed());
        assert_eq!(changed, plan);
    }

    #[test]
    fn the_same_shape_changes_nothing() {
        let plan = articles(2);
        let shape = plan.pieces().next().unwrap().geometry.clone().unwrap();
        let shapes = ArticleShapes::from([(article(), shape)]);
        assert!(
            plan.exchange(&shapes, Tolerance::default())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_locked_piece_keeps_its_shape() {
        let mut plan = articles(2);
        let lock = plan.set_locked(&[id(2)].into(), true).unwrap();
        plan.apply(&lock);
        let shapes = ArticleShapes::from([(article(), straight(90.0))]);
        let refused = plan.exchange(&shapes, Tolerance::default());
        assert_eq!(refused, Err(Refusal::Locked));
        assert_eq!(
            plan.parted_by_exchange(&shapes, Tolerance::default()).len(),
            1
        );
    }
}
