// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Laying a part of a line anew (R-TRK-22).

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Tolerance;
use crate::edit::Edit;
use crate::placing::NewPiece;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;
use crate::stretch::Link;
use crate::stretch::straight_ways;

/// The shortest track that is laid or left over.
pub(crate) const SHORTEST: Length = Length::from_millimetres(1.0);
/// The smallest change of a length that is one.
pub(crate) const LEAST_CHANGE: Length = Length::from_millimetres(0.05);

/// Track that takes the place of other track.
#[derive(Clone, Debug, PartialEq)]
pub struct Refit {
    pub(crate) removed: BTreeSet<ObjectId>,
    /// Pieces that stay as they are and move together.
    pub(crate) moved: BTreeSet<ObjectId>,
    pub(crate) movement: Placement,
    pub(crate) placed: Vec<NewPiece>,
    articles: Vec<Arc<Article>>,
    pub(crate) remaining: Length,
}

impl Refit {
    /// Takes `removed` away and lays nothing yet.
    pub(crate) fn new(removed: BTreeSet<ObjectId>) -> Self {
        Self {
            removed,
            moved: BTreeSet::new(),
            movement: Placement::IDENTITY,
            placed: Vec::new(),
            articles: Vec::new(),
            remaining: Length::ZERO,
        }
    }

    /// The articles that the new pieces use.
    #[must_use]
    pub fn articles(&self) -> &[Arc<Article>] {
        &self.articles
    }

    /// The length of the gap for which no piece is short enough, or zero.
    #[must_use]
    pub const fn remaining(&self) -> Length {
        self.remaining
    }

    /// The track on `plan` that is new or lies elsewhere afterwards.
    #[must_use]
    pub fn curves(&self, plan: &TrackPlan) -> Vec<Curve> {
        let placed = self.placed.iter().flat_map(|piece| {
            let curves = piece.geometry.curves().into_iter();
            curves.map(|curve| curve.placed(piece.placement))
        });
        let moved = self.moved.iter().filter_map(|id| plan.piece(*id));
        let moved = moved.flat_map(|piece| piece.curves());
        placed
            .chain(moved.map(|curve| curve.placed(self.movement)))
            .collect()
    }

    /// Lays a piece of `article` at this place.
    pub(crate) fn place(&mut self, article: Arc<Article>, placement: Placement, layer: ObjectId) {
        let piece = NewPiece::of_article(&article, placement, layer);
        self.placed.push(piece);
        if self.articles.iter().all(|known| known.id != article.id) {
            self.articles.push(article);
        }
    }

    /// Lays straights one after the other from `start` on.
    pub(crate) fn lay(&mut self, straights: Vec<Arc<Article>>, start: Pose, layer: ObjectId) {
        let mut at = start;
        for article in straights {
            let geometry = &article.track.geometry;
            let ends = straight_ways(geometry).first().and_then(|[entry, exit]| {
                Some([geometry.endpoint(*entry)?, geometry.endpoint(*exit)?])
            });
            let Some([entry, exit]) = ends else {
                continue;
            };
            let placement = Placement::aligning(entry, at.reversed());
            at = placement.pose(exit);
            self.place(article, placement, layer);
        }
    }

    /// Lays track like `link` of another length, or none if that is too short.
    pub(crate) fn stretch(
        &mut self,
        link: &Link,
        start: Pose,
        length: Length,
    ) -> Result<(), GeometryError> {
        if length >= SHORTEST {
            self.placed.push(link.of_length(start, length)?);
        }
        Ok(())
    }
}

/// The movement by `distance` in the direction of `pose`.
pub(crate) fn along(pose: Pose, distance: Length) -> Placement {
    Placement::new(pose.tangent() * distance.millimetres(), Angle::ZERO)
}

impl TrackPlan {
    /// Lays track anew, numbered from `first_id` on. Joints with the track that stays are insulated
    /// afterwards as they were before.
    ///
    /// # Errors
    ///
    /// The refusal says that a piece is gone or locked.
    pub fn refit(
        &self,
        refit: &Refit,
        first_id: ObjectId,
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        let kept: Vec<_> = refit
            .removed
            .iter()
            .flat_map(|piece| self.connections_of(*piece))
            .filter(|(_, other)| !refit.removed.contains(&other.piece))
            .map(|(_, other)| (other, self.insulation(other)))
            .collect();
        let mut after = self.clone();
        let mut edit = Edit::default();
        let mut follow = |after: &mut Self, step: Edit| {
            after.apply(&step);
            edit.append(step);
        };
        let step = after.remove(&refit.removed)?;
        follow(&mut after, step);
        let step = after.move_pieces(&refit.moved, refit.movement, tolerance)?;
        follow(&mut after, step);
        let step = after.place(refit.placed.iter().cloned(), first_id, tolerance)?;
        follow(&mut after, step);
        for (end, insulation) in kept {
            if after.is_connected(end) && after.insulation(end) != insulation {
                let step = after.insulate(end, insulation)?;
                follow(&mut after, step);
            }
        }
        Ok(edit)
    }

    /// Every piece that is joined to `piece` without a way through `barrier`.
    pub(crate) fn beyond(
        &self,
        piece: ObjectId,
        barrier: &BTreeSet<ObjectId>,
    ) -> BTreeSet<ObjectId> {
        self.reached([piece], |next| !barrier.contains(&next.id))
    }
}
