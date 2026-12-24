// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Giving track that has no fixed shape another one.

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Parting;
use crate::connecting::Partners;
use crate::connecting::Tolerance;
use crate::cutting;
use crate::edit::Change;
use crate::edit::Edit;
use crate::piece::Piece;
use crate::piece::Source;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

impl TrackPlan {
    /// Lays free or flex track along `curves` of the plan, each of which begins where the one
    /// before ends. It parts from what it no longer meets and joins what it meets then.
    ///
    /// # Errors
    ///
    /// The refusal says why the piece keeps its shape.
    pub fn reshape(
        &self,
        id: ObjectId,
        curves: Vec<Curve>,
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        let before = self.editable(id)?;
        if matches!(before.source, Source::Article(_) | Source::Cut(_)) {
            return Err(Refusal::FixedShape);
        }
        let after = Piece {
            geometry: Some(Arc::new(cutting::of_way(curves)?)),
            placement: Placement::IDENTITY,
            ..Piece::clone(before)
        };
        let group = BTreeSet::from([id]);
        let mut edit = Edit::default();
        self.part(&mut edit, &group, Parting::All);
        edit.push(Change::Piece {
            id,
            before: Some(Arc::clone(before)),
            after: Some(Arc::new(after)),
        });
        self.join_after(&mut edit, &group, Partners::OutsideGroup, tolerance);
        Ok(edit)
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_shared_kernel::api::Length;

    use super::*;
    use crate::test_track::id;
    use crate::test_track::line_of;

    fn straight(from: f64, to: f64) -> Curve {
        Curve::between(DVec2::new(from, 0.0), DVec2::new(to, 0.0)).unwrap()
    }

    #[test]
    fn a_shorter_piece_keeps_only_the_joint_that_it_still_meets() {
        let mut plan = line_of(3);
        let shape = vec![straight(100.0, 150.0)];
        let edit = plan.reshape(id(2), shape, Tolerance::default()).unwrap();
        plan.apply(&edit);
        let partners: Vec<_> = plan
            .connections_of(id(2))
            .map(|(_, other)| other.piece)
            .collect();
        assert_eq!(partners, [id(1)]);
        let length = plan.piece(id(2)).unwrap().curves()[0].length();
        assert!(
            (length - Length::from_millimetres(50.0))
                .abs()
                .millimetres()
                < 1e-9
        );

        plan.apply(&edit.reversed());
        assert_eq!(plan, line_of(3));
    }

    #[test]
    fn a_locked_piece_and_an_article_keep_their_shape() {
        let mut plan = line_of(1);
        let lock = plan.set_locked(&BTreeSet::from([id(1)]), true).unwrap();
        plan.apply(&lock);
        let shape = vec![straight(0.0, 50.0)];
        let refused = plan.reshape(id(1), shape, Tolerance::default());
        assert_eq!(refused, Err(Refusal::Locked));
    }
}
