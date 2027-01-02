// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Placing pieces and taking them away.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Parting;
use crate::connecting::Partners;
use crate::connecting::Tolerance;
use crate::edit::Change;
use crate::edit::Edit;
use crate::object::Object;
use crate::piece::ImportedAs;
use crate::piece::Piece;
use crate::piece::Source;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;
use crate::track_bed::TrackBed;

/// A piece that is not part of the plan yet.
#[derive(Clone, Debug, PartialEq)]
pub struct NewPiece {
    /// What it is made of.
    pub source: Source,
    /// Its shape about its own origin.
    pub geometry: Arc<TrackGeometry>,
    /// Where it goes.
    pub placement: Placement,
    /// The layer it goes on.
    pub layer: ObjectId,
    /// The set heights of its endpoints.
    pub heights: BTreeMap<EndpointIndex, Length>,
    /// What it lies on and what covers it.
    pub bed: TrackBed,
    /// What a file it was imported from says about it, while it has no article.
    pub imported_as: Option<Arc<ImportedAs>>,
}

impl NewPiece {
    /// A piece of `article`.
    #[must_use]
    pub fn of_article(article: &Article, placement: Placement, layer: ObjectId) -> Self {
        let source = if matches!(article.track.measures, Measures::Flex { .. }) {
            Source::Flex(article.id)
        } else {
            Source::Article(article.id)
        };
        Self {
            source,
            geometry: Arc::new(article.track.geometry.clone()),
            placement,
            layer,
            heights: BTreeMap::new(),
            bed: TrackBed::default(),
            imported_as: None,
        }
    }

    /// Track of no article along `curve`.
    #[must_use]
    pub fn free(curve: Curve, layer: ObjectId) -> Self {
        Self::shaped(TrackGeometry::of_curve(curve), layer)
    }

    /// Track of no article that has this shape on the plan.
    #[must_use]
    pub fn shaped(geometry: TrackGeometry, layer: ObjectId) -> Self {
        Self {
            source: Source::Free,
            geometry: Arc::new(geometry),
            placement: Placement::IDENTITY,
            layer,
            heights: BTreeMap::new(),
            bed: TrackBed::default(),
            imported_as: None,
        }
    }

    /// A piece of the flex track `article` along `curve`.
    #[must_use]
    pub fn flex(article: ArticleId, curve: Curve, layer: ObjectId) -> Self {
        Self {
            source: Source::Flex(article),
            ..Self::free(curve, layer)
        }
    }

    pub(crate) fn with_id(self, id: ObjectId) -> Piece {
        Piece {
            id,
            source: self.source,
            geometry: Some(self.geometry),
            placement: self.placement,
            layer: self.layer,
            is_locked: false,
            heights: self.heights,
            bed: self.bed,
            imported_as: self.imported_as,
        }
    }
}

impl TrackPlan {
    /// Places pieces, numbered from `first_id` on, and joins them to what they meet.
    ///
    /// # Errors
    ///
    /// The refusal says why nothing was placed.
    pub fn place(
        &self,
        pieces: impl IntoIterator<Item = NewPiece>,
        first_id: ObjectId,
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        let (mut edit, placed) = self.add(pieces, first_id)?;
        let placed = placed.into_iter().collect();
        self.join_after(&mut edit, &placed, Partners::Any, tolerance);
        Ok(edit)
    }

    /// Adds pieces, numbered from `first_id` on, without joining them; returns their IDs too.
    pub(crate) fn add(
        &self,
        pieces: impl IntoIterator<Item = NewPiece>,
        first_id: ObjectId,
    ) -> Result<(Edit, Vec<ObjectId>), Refusal> {
        let mut next = Some(first_id);
        let mut placed = Vec::new();
        let mut edit = Edit::default();
        for piece in pieces {
            let layer = self.layer(piece.layer).ok_or(Refusal::UnknownLayer)?;
            if layer.is_locked {
                return Err(Refusal::Locked);
            }
            if !piece.placement.is_within_reach() {
                return Err(Refusal::OutOfRange);
            }
            let id = next.ok_or(Refusal::Full)?;
            next = id.next();
            placed.push(id);
            edit.push(Change::Piece {
                id,
                before: None,
                after: Some(Arc::new(piece.with_id(id))),
            });
        }
        Ok((edit, placed))
    }

    /// Takes objects away, pieces together with their connections.
    ///
    /// # Errors
    ///
    /// The refusal says that an object is unknown or locked.
    pub fn remove(&self, pieces: &BTreeSet<ObjectId>) -> Result<Edit, Refusal> {
        let removed = pieces
            .iter()
            .map(|id| self.editable_object(*id))
            .collect::<Result<Vec<_>, _>>()?;
        let mut edit = Edit::default();
        self.part(&mut edit, pieces, Parting::All);
        for object in removed {
            edit.push(match object {
                Object::Piece(piece) => Change::Piece {
                    id: piece.id,
                    before: Some(Arc::clone(piece)),
                    after: None,
                },
                Object::Drawing(drawing) => Change::Drawing {
                    id: drawing.id,
                    before: Some(Arc::clone(drawing)),
                    after: None,
                },
            });
        }
        Ok(edit)
    }
}
