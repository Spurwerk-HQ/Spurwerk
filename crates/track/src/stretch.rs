// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Straight track of several pieces, which can be laid anew in other lengths (R-TRK-22).

use std::sync::Arc;

use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connection::Insulation;
use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::piece::Source;
use crate::placing::NewPiece;
use crate::plan::TrackPlan;

/// How much longer than the distance of its ends a straight way may be, in millimetres.
const STRAIGHT: f64 = 1e-6;

/// A straight piece on the way along a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Link {
    /// The endpoint at which the way enters it.
    pub(crate) entry: EndpointRef,
    /// The endpoint at which the way leaves it.
    pub(crate) exit: EndpointRef,
    pub(crate) length: Length,
    pub(crate) source: Source,
    pub(crate) layer: ObjectId,
}

impl Link {
    /// Whether the piece can have any length.
    pub(crate) const fn is_elastic(&self) -> bool {
        matches!(self.source, Source::Free | Source::Flex(_))
    }

    const fn reversed(self) -> Self {
        Self {
            entry: self.exit,
            exit: self.entry,
            ..self
        }
    }

    /// Track like this piece of another length, which begins at `start`.
    pub(crate) fn of_length(&self, start: Pose, length: Length) -> Result<NewPiece, GeometryError> {
        let curve = Curve::straight(start, length)?;
        Ok(NewPiece {
            source: self.source,
            geometry: Arc::new(TrackGeometry::of_curve(curve)),
            placement: Placement::IDENTITY,
            layer: self.layer,
            imported_as: None,
        })
    }
}

/// The straight ways through a piece of this shape.
pub(crate) fn straight_ways(geometry: &TrackGeometry) -> Vec<[EndpointIndex; 2]> {
    let mut ways: Vec<[EndpointIndex; 2]> = Vec::new();
    for route in geometry.routes() {
        let Some((from, to)) = route.from().zip(route.to()) else {
            continue;
        };
        let [Some(one), Some(other)] = [from, to].map(|index| geometry.endpoint(index)) else {
            continue;
        };
        let distance = one.position.distance(other.position);
        let is_straight = route.length().millimetres() - distance < STRAIGHT;
        if is_straight && !ways.contains(&[from, to]) {
            ways.push([from, to]);
        }
    }
    ways
}

impl TrackPlan {
    /// The straight pieces around `piece` in the order of the way along them, up to the next curve,
    /// turnout, insulated joint or piece that cannot be changed. Empty if `piece` is none itself.
    pub(crate) fn stretch(&self, piece: ObjectId) -> Vec<Link> {
        let Some(link) = self.piece(piece).and_then(|piece| self.link(piece)) else {
            return Vec::new();
        };
        let before = self.straights_from(link.entry).into_iter().rev();
        let after = self.straights_from(link.exit);
        let before = before.map(Link::reversed);
        before.chain([link]).chain(after).collect()
    }

    /// The straight pieces that follow each other beyond the endpoint `from` of another piece.
    pub(crate) fn straights_from(&self, from: EndpointRef) -> Vec<Link> {
        let mut links: Vec<Link> = Vec::new();
        let mut end = from;
        while let Some(next) = self.connected(end)
            && self.insulation(end) == Insulation::None
            && next.piece != from.piece
            && links.iter().all(|link| link.entry.piece != next.piece)
            && let Some(link) = self.piece(next.piece).and_then(|piece| self.link(piece))
        {
            let link = if link.entry == next {
                link
            } else {
                link.reversed()
            };
            end = link.exit;
            links.push(link);
        }
        links
    }

    /// The piece as a link, if it is plain straight track that can be changed.
    fn link(&self, piece: &Piece) -> Option<Link> {
        let geometry = piece.geometry.as_deref()?;
        let ways = straight_ways(geometry);
        let ([[entry, exit]], 2) = (ways.as_slice(), geometry.endpoints().len()) else {
            return None;
        };
        let [entry, exit] = [*entry, *exit].map(|index| EndpointRef {
            piece: piece.id,
            index,
        });
        self.is_editable(piece.id).then_some(Link {
            entry,
            exit,
            length: piece.length(),
            source: piece.source,
            layer: piece.layer,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_track::fork;
    use crate::test_track::id;
    use crate::test_track::line_of;

    fn pieces(links: &[Link]) -> Vec<ObjectId> {
        links.iter().map(|link| link.entry.piece).collect()
    }

    #[test]
    fn a_stretch_reaches_to_what_is_not_plain_straight_track() {
        let mut plan = line_of(4);
        assert_eq!(pieces(&plan.stretch(id(2))), [id(1), id(2), id(3), id(4)]);
        let end = {
            let mut joints = plan.connections_of(id(3));
            joints.find(|(_, other)| other.piece == id(4)).unwrap().0
        };
        let edit = plan.insulate(end, Insulation::Both).unwrap();
        plan.apply(&edit);
        assert_eq!(pieces(&plan.stretch(id(2))), [id(1), id(2), id(3)]);

        let plan = fork();
        assert_eq!(pieces(&plan.stretch(id(1))), [id(1)]);
        assert_eq!(plan.stretch(id(2)), []);
    }

    #[test]
    fn the_links_lead_along_the_way() {
        let plan = line_of(3);
        let links = plan.stretch(id(3));
        for pair in links.windows(2) {
            assert_eq!(plan.connected(pair[0].exit), Some(pair[1].entry));
        }
    }
}
