// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Mirroring pieces, where a left turnout becomes a right one (R-TRK-14).

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::MirrorImage;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::annotating::redrawn;
use crate::connecting::Parting;
use crate::connecting::Partners;
use crate::connecting::Tolerance;
use crate::connection::Connection;
use crate::cutting;
use crate::edit::Change;
use crate::edit::Edit;
use crate::moving::changed;
use crate::object::Object;
use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::piece::Source;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

/// The article that takes the place of another in a mirrored plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Counterpart {
    /// The article.
    pub article: ArticleId,
    /// Its shape.
    pub geometry: Arc<TrackGeometry>,
}

impl TrackPlan {
    /// Mirrors objects together by `movement`, a mirroring placement of the whole plan.
    ///
    /// Articles that are not their own mirror image become their counterparts. The pieces stay
    /// joined to each other, part from the rest and join what they meet then.
    ///
    /// # Errors
    ///
    /// The refusal says that a piece is unknown, locked or without a shape, that an article has no
    /// counterpart or that the movement does not mirror.
    pub fn mirror_pieces(
        &self,
        pieces: &BTreeSet<ObjectId>,
        movement: Placement,
        counterparts: &BTreeMap<ArticleId, Counterpart>,
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        if !movement.is_finite() || !movement.is_mirrored() {
            return Err(Refusal::OutOfRange);
        }
        let mut edit = Edit::default();
        self.part(&mut edit, pieces, Parting::All);
        let mut images = BTreeMap::new();
        for id in pieces {
            let before = match self.editable_object(*id)? {
                Object::Piece(piece) => piece,
                Object::Drawing(before) => {
                    edit.push(redrawn(before, before.placed(movement)));
                    continue;
                }
            };
            let (after, image) = mirrored(before, movement, counterparts)?;
            images.insert(*id, image);
            edit.push(changed(before, after));
        }
        let mirrored_end = |end: EndpointRef| {
            let index = match images.get(&end.piece)? {
                Some(image) => image.end(end.index)?,
                None => end.index,
            };
            Some(EndpointRef { index, ..end })
        };
        for connection in self.connections() {
            let [one, other] = connection.ends().map(mirrored_end);
            if let Some((one, other)) = one.zip(other) {
                let insulation = connection.insulation().swapped();
                let connection = Connection::insulated(one, other, insulation);
                edit.push(Change::Joined(connection));
            }
        }
        self.join_after(&mut edit, pieces, Partners::OutsideGroup, tolerance);
        Ok(edit)
    }
}

/// The piece after `movement`, and how its endpoints changed places if they did.
fn mirrored(
    before: &Piece,
    movement: Placement,
    counterparts: &BTreeMap<ArticleId, Counterpart>,
) -> Result<(Piece, Option<MirrorImage>), Refusal> {
    let geometry = before.geometry.as_ref().ok_or(Refusal::UnknownShape)?;
    let placement = before.placement.then(movement);
    let after = Piece {
        placement,
        ..before.clone()
    };
    if !placement.is_mirrored() {
        return Ok((after, None));
    }
    let Source::Article(article) = before.source else {
        let curves = after.curves();
        let after = Piece {
            geometry: Some(Arc::new(cutting::of_way(curves)?)),
            placement: Placement::IDENTITY,
            ..after
        };
        return Ok((after, None));
    };
    let own = Counterpart {
        article,
        geometry: Arc::clone(geometry),
    };
    let candidates = [Some(&own), counterparts.get(&article)];
    let mut images = candidates.into_iter().flatten().filter_map(|candidate| {
        let image = geometry.mirror_image_in(&candidate.geometry)?;
        Some((candidate, image))
    });
    let (counterpart, image) = images.next().ok_or(Refusal::NoCounterpart)?;
    let upright = Placement::new(placement.offset(), placement.rotation());
    let after = Piece {
        source: Source::Article(counterpart.article),
        geometry: Some(Arc::clone(&counterpart.geometry)),
        placement: image.placement.then(upright),
        heights: image_of(&after.heights, &image),
        ..after
    };
    Ok((after, Some(image)))
}

/// The heights at the ends that take the place of the old ones.
fn image_of(
    heights: &BTreeMap<EndpointIndex, Length>,
    image: &MirrorImage,
) -> BTreeMap<EndpointIndex, Length> {
    let heights = heights.iter();
    let heights = heights.filter_map(|(end, height)| Some((image.end(*end)?, *height)));
    heights.collect()
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_geometry::api::Side;

    use super::*;
    use crate::connection::Insulation;
    use crate::placing::NewPiece;
    use crate::test_track::after;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::turnout_to;

    const LEFT: ArticleId = ArticleId::from_random([1; 16]);
    const RIGHT: ArticleId = ArticleId::from_random([2; 16]);

    fn counterparts() -> BTreeMap<ArticleId, Counterpart> {
        let right = Counterpart {
            article: RIGHT,
            geometry: Arc::new(turnout_to(Side::Right)),
        };
        BTreeMap::from([(LEFT, right)])
    }

    /// A line of three straights with a left turnout behind it, whose joint is insulated.
    fn line_with_turnout() -> TrackPlan {
        let mut plan = line_of(3);
        let end = EndpointRef {
            piece: id(3),
            index: EndpointIndex(1),
        };
        let geometry = turnout_to(Side::Left);
        let placement = plan.placement_at(&geometry, EndpointIndex(0), end, false);
        let turnout = NewPiece {
            source: Source::Article(LEFT),
            placement: placement.unwrap(),
            ..NewPiece::shaped(geometry, plan.layers()[0].id)
        };
        plan.apply(&plan.place([turnout], id(4), Tolerance::default()).unwrap());
        plan.apply(&plan.insulate(end, Insulation::Left).unwrap());
        plan
    }

    #[test]
    fn a_mirrored_turnout_keeps_the_heights_of_its_ends() {
        let before = line_with_turnout();
        let branch = EndpointRef {
            piece: id(4),
            index: EndpointIndex(2),
        };
        let height = Some(Length::from_millimetres(12.0));
        let before = after(&before, &before.set_height(branch, height).unwrap());
        let all = before.pieces().map(|piece| piece.id).collect();
        let mirror = Placement::IDENTITY.mirrored();
        let edit = before.mirror_pieces(&all, mirror, &counterparts(), Tolerance::default());
        let mirrored = after(&before, &edit.unwrap());
        let turnout = mirrored.piece(id(4)).unwrap();
        let (end, _) = turnout.heights.first_key_value().unwrap();
        let (old, new) = (before.endpoint(branch), turnout.endpoint(*end));
        let expected = old.unwrap().position * DVec2::new(1.0, -1.0);
        assert!(new.unwrap().position.distance(expected) < 1e-6);
    }

    #[test]
    fn a_left_turnout_becomes_the_right_one_and_keeps_its_joints() {
        let before = line_with_turnout();
        let all = before.pieces().map(|piece| piece.id).collect();
        let mirror = Placement::IDENTITY.mirrored();
        let edit = before
            .mirror_pieces(&all, mirror, &counterparts(), Tolerance::default())
            .unwrap();
        let mut plan = before.clone();
        plan.apply(&edit);
        let turnout = plan.piece(id(4)).unwrap();
        assert_eq!(turnout.source, Source::Article(RIGHT));
        assert!(plan.pieces().all(|piece| !piece.placement.is_mirrored()));
        assert_eq!(plan.connections().count(), 3);
        for connection in plan.connections() {
            let [one, other] = connection.ends().map(|end| plan.endpoint(end).unwrap());
            assert!(Tolerance::default().joins(one, other));
        }
        let joint = EndpointRef {
            piece: id(3),
            index: EndpointIndex(1),
        };
        assert_eq!(plan.insulation(joint), Insulation::Right);
        plan.apply(&edit.reversed());
        assert_eq!(plan, before);
    }

    #[test]
    fn nothing_changes_while_an_article_has_no_counterpart() {
        let plan = line_with_turnout();
        let mirror = Placement::IDENTITY.mirrored();
        let all = plan.pieces().map(|piece| piece.id).collect();
        let refused = plan.mirror_pieces(&all, mirror, &BTreeMap::new(), Tolerance::default());
        assert_eq!(refused, Err(Refusal::NoCounterpart));
        let moved = plan.move_pieces(&all, mirror, Tolerance::default());
        assert_eq!(moved, Err(Refusal::OutOfRange));
    }
}
