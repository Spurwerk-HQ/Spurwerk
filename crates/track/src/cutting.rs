// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cutting and joining track that has no fixed shape.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::TrackGeometryError;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Parting;
use crate::connection::Connection;
use crate::edit::Change;
use crate::edit::Edit;
use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::piece::Source;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

/// The endpoints of track with one way.
pub(crate) const START: EndpointIndex = EndpointIndex(0);
pub(crate) const END: EndpointIndex = EndpointIndex(1);

/// A cut closer than this to the end of a curve goes to the end itself.
const SHORTEST_PART: Length = Length::from_millimetres(1.0);

/// Which track a cut may go through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cutting {
    /// Only track that has no fixed shape.
    LooseTrack,
    /// Articles too, which cannot be used whole afterwards.
    AnyTrack,
}

impl TrackPlan {
    /// Cuts track with one way at the place nearest to `point`. The part behind the cut gets the ID
    /// `new_id`, and the two parts are joined.
    ///
    /// # Errors
    ///
    /// The refusal says why the piece stays whole.
    pub fn split(
        &self,
        id: ObjectId,
        point: DVec2,
        new_id: ObjectId,
        cutting: Cutting,
    ) -> Result<Edit, Refusal> {
        let whole = self.editable(id)?;
        let piece = &cuttable(whole, cutting)?;
        let (front, back) = cut(way(piece)?, point)?;
        let (front, back) = (of_way(front)?, of_way(back)?);
        let mut edit = Edit::default();
        self.part(&mut edit, &BTreeSet::from([id]), Parting::All);
        edit.push(Change::Piece {
            id,
            before: Some(Arc::clone(whole)),
            after: Some(Arc::new(Piece {
                heights: height_at(piece, START),
                ..with_shape(piece, id, front)
            })),
        });
        edit.push(Change::Piece {
            id: new_id,
            before: None,
            after: Some(Arc::new(Piece {
                heights: height_at(piece, END),
                ..with_shape(piece, new_id, back)
            })),
        });
        let end = |piece, index| EndpointRef { piece, index };
        edit.push(Change::Joined(Connection::new(
            end(id, END),
            end(new_id, START),
        )));
        for (own, other) in self.connections_of(id) {
            let insulation = self.insulation(own);
            let own = if own.index == END {
                end(new_id, END)
            } else {
                own
            };
            edit.push(Change::Joined(Connection::insulated(
                own, other, insulation,
            )));
        }
        Ok(edit)
    }

    /// Makes one piece of two joined pieces of free track, or of flex track of one article. It keeps
    /// the ID of the piece of `end`.
    ///
    /// # Errors
    ///
    /// The refusal says why the pieces stay two.
    pub fn merge(&self, end: EndpointRef) -> Result<Edit, Refusal> {
        let other = self.connected(end).ok_or(Refusal::UnknownEndpoint)?;
        let (first, second) = (self.editable(end.piece)?, self.editable(other.piece)?);
        let is_cut = matches!(first.source, Source::Cut(_));
        if first.source != second.source || is_cut || first.id == second.id {
            return Err(Refusal::FixedShape);
        }
        let mut curves = way(first)?;
        if end.index == START {
            curves = reversed(&curves);
        }
        let mut rest = way(second)?;
        if other.index == END {
            rest = reversed(&rest);
        }
        curves.extend(rest);
        let imported_as = first.imported_as.clone();
        let outer = [(first, end, START), (second, other, END)];
        let heights = outer.into_iter().filter_map(|(piece, near, at)| {
            let far = if near.index == START { END } else { START };
            Some((at, *piece.heights.get(&far)?))
        });
        let merged = Piece {
            heights: heights.collect(),
            imported_as: imported_as.filter(|own| second.imported_as.as_ref() == Some(own)),
            ..with_shape(first, first.id, of_way(curves)?)
        };

        let mut edit = Edit::default();
        let both = BTreeSet::from([first.id, second.id]);
        self.part(&mut edit, &both, Parting::All);
        edit.push(Change::Piece {
            id: second.id,
            before: Some(Arc::clone(second)),
            after: None,
        });
        edit.push(Change::Piece {
            id: first.id,
            before: Some(Arc::clone(first)),
            after: Some(Arc::new(merged)),
        });
        let far = [(end, START), (other, END)];
        for (near, index) in far {
            let outer = self
                .connections_of(near.piece)
                .find(|(own, partner)| *own != near && !both.contains(&partner.piece));
            if let Some((outer, partner)) = outer {
                let insulation = self.insulation(outer);
                let own = EndpointRef {
                    piece: first.id,
                    index,
                };
                edit.push(Change::Joined(Connection::insulated(
                    own, partner, insulation,
                )));
            }
        }
        Ok(edit)
    }
}

/// The set height of `piece` at `end` alone.
fn height_at(piece: &Piece, end: EndpointIndex) -> BTreeMap<EndpointIndex, Length> {
    let height = piece.heights.get(&end);
    height.map(|height| (end, *height)).into_iter().collect()
}

/// `piece` as it goes under the saw.
fn cuttable(piece: &Piece, cutting: Cutting) -> Result<Piece, Refusal> {
    match (piece.source, cutting) {
        (Source::Article(_), Cutting::LooseTrack) => Err(Refusal::FixedShape),
        (Source::Article(article), Cutting::AnyTrack) => Ok(Piece {
            source: Source::Cut(article),
            ..piece.clone()
        }),
        (Source::Flex(_) | Source::Cut(_) | Source::Free, _) => Ok(piece.clone()),
    }
}

/// The curves of a piece with one way and no fixed shape, on the layout.
pub(crate) fn way(piece: &Piece) -> Result<Vec<Curve>, Refusal> {
    if piece.geometry.is_none() {
        return Err(Refusal::UnknownShape);
    }
    let is_loose = !matches!(piece.source, Source::Article(_)) && piece.is_plain();
    let way = piece.only_way().filter(|_| is_loose);
    let curves = way.ok_or(Refusal::FixedShape)?.curves().iter();
    Ok(curves.map(|curve| curve.placed(piece.placement)).collect())
}

pub(crate) fn reversed(curves: &[Curve]) -> Vec<Curve> {
    curves.iter().rev().map(Curve::reversed).collect()
}

/// The curves before and behind the place nearest to `point`.
fn cut(mut curves: Vec<Curve>, point: DVec2) -> Result<(Vec<Curve>, Vec<Curve>), Refusal> {
    let (place, nearest) = curves
        .iter()
        .map(|curve| curve.nearest(point))
        .enumerate()
        .min_by(|(_, left), (_, right)| left.distance.total_cmp(&right.distance))
        .ok_or(Refusal::UnknownShape)?;
    let mut back = curves.split_off(place);
    let whole = back.remove(0);
    if nearest.along < SHORTEST_PART {
        back.insert(0, whole);
    } else if whole.length() - nearest.along < SHORTEST_PART {
        curves.push(whole);
    } else {
        curves.push(whole.part(Length::ZERO, nearest.along)?);
        back.insert(0, whole.part(nearest.along, whole.length())?);
    }
    Ok((curves, back))
}

pub(crate) fn of_way(curves: Vec<Curve>) -> Result<TrackGeometry, Refusal> {
    let (Some(first), Some(last)) = (curves.first(), curves.last()) else {
        return Err(GeometryError::NoLength.into());
    };
    let endpoints = vec![first.start().reversed(), last.end()];
    TrackGeometry::new(endpoints, [(String::new(), vec![curves])]).map_err(|error| {
        if error == TrackGeometryError::Gap {
            Refusal::Apart
        } else {
            Refusal::OutOfRange
        }
    })
}

pub(crate) fn with_shape(piece: &Piece, id: ObjectId, geometry: TrackGeometry) -> Piece {
    Piece {
        id,
        geometry: Some(Arc::new(geometry)),
        placement: Placement::IDENTITY,
        ..piece.clone()
    }
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::ArticleId;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::piece::ImportedAs;
    use crate::placing::NewPiece;
    use crate::test_track::after;
    use crate::test_track::fork;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::with;

    fn lengths(plan: &TrackPlan) -> Vec<f64> {
        plan.pieces()
            .map(|piece| {
                let curves = piece.curves();
                curves
                    .iter()
                    .map(|curve| curve.length().millimetres())
                    .sum()
            })
            .collect()
    }

    #[test]
    fn free_track_with_several_ways_or_one_end_keeps_its_shape() {
        let plan = fork();
        let middle = DVec2::new(100.0, 0.0);
        let cut = plan.split(id(2), middle, id(9), Cutting::AnyTrack);
        assert_eq!(cut, Err(Refusal::FixedShape));
        let bent = plan.reshape(
            id(2),
            plan.piece(id(1)).unwrap().curves(),
            Tolerance::default(),
        );
        assert_eq!(bent, Err(Refusal::FixedShape));

        let curve = Curve::between(DVec2::ZERO, DVec2::new(100.0, 0.0)).unwrap();
        let ways = [(String::new(), vec![vec![curve]])];
        let buffer = TrackGeometry::new(vec![curve.start().reversed()], ways).unwrap();
        let layer = plan.layers()[0].id;
        let buffer = NewPiece {
            geometry: Arc::new(buffer),
            ..NewPiece::free(curve, layer)
        };
        let plan = with(&TrackPlan::default(), [buffer]);
        assert!(!plan.piece(id(1)).unwrap().has_free_shape());
        let cut = plan.split(id(1), middle, id(9), Cutting::AnyTrack);
        assert_eq!(cut, Err(Refusal::FixedShape));
    }

    #[test]
    fn the_parts_of_an_imported_piece_know_where_it_is_from() {
        let imported = |name: &str| {
            Some(Arc::new(ImportedAs {
                tool: "Example".to_owned(),
                brand: String::new(),
                number: "1".to_owned(),
                name: name.to_owned(),
            }))
        };
        let line = line_of(2);
        let pieces = line.pieces().zip([imported("one"), imported("other")]);
        let pieces = pieces.map(|(piece, imported_as)| Piece {
            imported_as,
            ..Piece::clone(piece)
        });
        let layers = line.layers().to_vec();
        let plan = TrackPlan::from_parts(layers, pieces, line.connections()).unwrap();
        let edit = plan.split(id(1), DVec2::new(50.0, 0.0), id(9), Cutting::LooseTrack);
        let halves = after(&plan, &edit.unwrap());
        let of = |plan: &TrackPlan, number| plan.piece(id(number)).unwrap().imported_as.clone();
        assert_eq!(
            (of(&halves, 1), of(&halves, 9)),
            (imported("one"), imported("one"))
        );

        let joint = |piece| EndpointRef {
            piece: id(piece),
            index: END,
        };
        let whole = after(&halves, &halves.merge(joint(1)).unwrap());
        assert_eq!(of(&whole, 1), imported("one"));
        let mixed = after(&whole, &whole.merge(joint(1)).unwrap());
        assert_eq!(of(&mixed, 1), None);
    }

    #[test]
    fn a_cut_piece_stays_joined_to_its_neighbours() {
        let mut plan = line_of(3);
        let whole = plan.clone();
        let edit = plan
            .split(id(2), DVec2::new(130.0, 20.0), id(4), Cutting::LooseTrack)
            .unwrap();
        plan.apply(&edit);
        assert_eq!(plan.connections().count(), 3);
        let measured = lengths(&plan);
        for (length, expected) in measured.iter().zip([100.0, 30.0, 100.0, 70.0]) {
            assert!((length - expected).abs() < 1e-6, "{measured:?}");
        }
        assert_eq!(plan.open_endpoints().count(), 2);

        let end = EndpointRef {
            piece: id(4),
            index: START,
        };
        let merge = plan.merge(end).unwrap();
        plan.apply(&merge);
        assert_eq!(plan.connections().count(), 2);
        assert_eq!(plan.pieces().len(), 3);
        plan.apply(&merge.reversed());
        plan.apply(&edit.reversed());
        assert_eq!(plan, whole);
    }

    #[test]
    fn a_turnout_and_an_end_cannot_be_cut() {
        let plan = fork();
        let turnout = plan.split(id(2), DVec2::new(50.0, 0.0), id(9), Cutting::AnyTrack);
        assert_eq!(turnout, Err(Refusal::FixedShape));
        let end = plan.split(id(1), DVec2::new(-500.0, 0.0), id(9), Cutting::LooseTrack);
        assert_eq!(end, Err(Refusal::Curve(GeometryError::NoLength)));
    }

    #[test]
    fn an_article_is_cut_only_when_that_is_wanted() {
        let mut plan = line_of(3);
        let before = Arc::clone(plan.piece(id(2)).unwrap());
        let source = Source::Article(ArticleId::from_random([7; 16]));
        let sold = Arc::new(Piece {
            source,
            ..Piece::clone(&before)
        });
        let mut edit = Edit::default();
        edit.push(Change::Piece {
            id: id(2),
            before: Some(before),
            after: Some(sold),
        });
        plan.apply(&edit);
        let split = |cutting| plan.split(id(2), DVec2::new(130.0, 0.0), id(4), cutting);
        assert_eq!(split(Cutting::LooseTrack), Err(Refusal::FixedShape));
        let mut cut = plan.clone();
        cut.apply(&split(Cutting::AnyTrack).unwrap());
        let sources = [2, 4].map(|piece| cut.piece(id(piece)).unwrap().source);
        assert_eq!(sources.map(Source::article), [source.article(); 2]);
        assert!(sources.iter().all(|one| matches!(one, Source::Cut(_))));
        assert_eq!(cut.connections().count(), 3);
    }
}
