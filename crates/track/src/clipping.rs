// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Copying pieces, also into another plan (R-TRK-20).

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::EndpointIndex;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Partners;
use crate::connecting::Tolerance;
use crate::connection::Connection;
use crate::connection::Insulation;
use crate::drawing_look::NewDrawing;
use crate::edit::Change;
use crate::edit::Edit;
use crate::piece::EndpointRef;
use crate::piece::Source;
use crate::placing::NewPiece;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

/// Copies of pieces, of the joints between them and of drawing objects, which no longer depend on
/// their plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Clipping {
    pieces: Vec<NewPiece>,
    joints: Vec<Joint>,
    drawings: Vec<NewDrawing>,
}

/// Two endpoints of copied pieces, each of which is given by its place among the pieces.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Joint {
    ends: [(usize, EndpointIndex); 2],
    /// Seen from the first end.
    insulation: Insulation,
}

impl Clipping {
    /// The number of objects.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.pieces.len() + self.drawings.len()
    }

    /// The articles that the pieces use.
    #[must_use]
    pub fn articles(&self) -> BTreeSet<ArticleId> {
        let sources = self.pieces.iter().map(|piece| piece.source);
        sources.filter_map(Source::article).collect()
    }

    /// The contents of the files that belong to notes.
    pub fn files(&self) -> impl Iterator<Item = ContentHash> {
        let files = self
            .drawings
            .iter()
            .flat_map(|drawing| drawing.shape.files());
        files.map(|file| file.content)
    }

    /// The rectangle around the objects where they were copied.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        let curves = self.pieces.iter().flat_map(|piece| {
            let curves = piece.geometry.curves().into_iter();
            curves.map(|curve| curve.placed(piece.placement))
        });
        let drawings = self.drawings.iter().map(|drawing| drawing.shape.bounds());
        curves
            .map(|curve| Curve::bounds(&curve))
            .chain(drawings)
            .reduce(Bounds::union)
    }
}

impl TrackPlan {
    /// Copies objects, or returns `None` if there are none or a piece among them has no known shape.
    #[must_use]
    pub fn clipping(&self, objects: &BTreeSet<ObjectId>) -> Option<Clipping> {
        let drawings = objects.iter().filter_map(|id| self.drawing(*id));
        let drawings = drawings.map(|drawing| NewDrawing {
            shape: drawing.shape.clone(),
            look: drawing.look,
        });
        let drawings = drawings.collect();
        let is_piece = |id: &&ObjectId| self.drawing(**id).is_none();
        let pieces: Vec<_> = objects.iter().filter(is_piece).copied().collect();
        let copies: Option<Vec<_>> = pieces
            .iter()
            .map(|id| {
                let piece = self.piece(*id)?;
                Some(NewPiece {
                    source: piece.source,
                    geometry: Arc::clone(piece.geometry.as_ref()?),
                    placement: piece.placement,
                    layer: piece.layer,
                    heights: piece.heights.clone(),
                    bed: piece.bed,
                    imported_as: piece.imported_as.clone(),
                })
            })
            .collect();
        let place = |end: EndpointRef| {
            let place = pieces.iter().position(|id| *id == end.piece)?;
            Some((place, end.index))
        };
        let within = |end: &EndpointRef| pieces.contains(&end.piece);
        let joints = self
            .connections()
            .filter(|connection| connection.ends().iter().all(within));
        let joints = joints.filter_map(|connection| {
            let [one, other] = connection.ends();
            Some(Joint {
                ends: [place(one)?, place(other)?],
                insulation: connection.insulation(),
            })
        });
        let clipping = Clipping {
            joints: joints.collect(),
            pieces: copies?,
            drawings,
        };
        (clipping.count() > 0).then_some(clipping)
    }

    /// Places copies, moved by `movement` and all on one layer, numbered from `first_id` on.
    ///
    /// They are joined to each other as the copied pieces were, and to other track that they meet.
    ///
    /// # Errors
    ///
    /// The refusal says why nothing was placed.
    pub fn paste(
        &self,
        clipping: &Clipping,
        movement: Placement,
        layer: ObjectId,
        first_id: ObjectId,
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        let pieces = clipping.pieces.iter().map(|piece| NewPiece {
            placement: piece.placement.then(movement),
            layer,
            ..piece.clone()
        });
        let (mut edit, placed) = self.add(pieces, first_id)?;
        for joint in &clipping.joints {
            let end = |(place, index): (usize, EndpointIndex)| {
                let piece = *placed.get(place)?;
                Some(EndpointRef { piece, index })
            };
            let [one, other] = joint.ends.map(end);
            if let Some((one, other)) = one.zip(other) {
                let connection = Connection::insulated(one, other, joint.insulation);
                edit.push(Change::Joined(connection));
            }
        }
        if !clipping.drawings.is_empty() {
            let next = placed.last().map_or(Some(first_id), |id| id.next());
            let drawings = clipping.drawings.iter().cloned();
            let drawings = drawings.map(|drawing| NewDrawing {
                shape: drawing.shape.placed(movement),
                ..drawing
            });
            edit.append(self.annotate(drawings, layer, next.ok_or(Refusal::Full)?)?);
        }
        let placed = placed.into_iter().collect();
        self.join_after(&mut edit, &placed, Partners::OutsideGroup, tolerance);
        Ok(edit)
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::test_track::id;
    use crate::test_track::line_of;

    #[test]
    fn copies_keep_their_joints_and_join_what_they_meet() {
        let mut source = line_of(4);
        let joint = EndpointRef {
            piece: id(2),
            index: EndpointIndex(1),
        };
        source.apply(&source.insulate(joint, Insulation::Left).unwrap());
        let clipping = source.clipping(&[id(2), id(3)].into()).unwrap();
        assert_eq!(clipping.count(), 2);

        let mut plan = line_of(1);
        let layer = plan.layers()[0].id;
        let edit = plan
            .paste(
                &clipping,
                Placement::IDENTITY,
                layer,
                id(8),
                Tolerance::default(),
            )
            .unwrap();
        plan.apply(&edit);
        assert_eq!(plan.connections().count(), 2);
        let joint = EndpointRef {
            piece: id(8),
            index: EndpointIndex(1),
        };
        assert_eq!(plan.insulation(joint), Insulation::Left);

        let away = Placement::new(DVec2::new(0.0, 500.0), Angle::ZERO);
        let edit = plan.paste(&clipping, away, layer, id(20), Tolerance::default());
        plan.apply(&edit.unwrap());
        assert_eq!(plan.connections().count(), 3);
        assert_eq!(plan.clipping(&BTreeSet::new()), None);
    }
}
