// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Changing drawn track by one of its ends or by its length.

use glam::DVec2;
use spwk_catalogue::api::EndpointIndex;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Shape;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::drawing::DrawnTrack;
use crate::drawing::Undrawn;
use crate::drawing::curve_between;
use crate::drawing::curve_towards;
use crate::drawing::keeps;
use crate::piece::EndpointRef;
use crate::piece::Source;
use crate::plan::TrackPlan;

impl DrawnTrack {
    /// The same track as long as `length`, measured from the end that joins something. `None` if
    /// its shape cannot be that long.
    #[must_use]
    pub fn with_length(self, length: Length) -> Option<Self> {
        let is_from_end = self.start.is_none() && self.end.is_some();
        let from = if is_from_end {
            self.curve.reversed()
        } else {
            self.curve
        };
        let curve = match from.shape() {
            Shape::Straight => Curve::straight(from.start(), length),
            Shape::Arc { radius, side, .. } => {
                let turn = Angle::from_radians(length.millimetres() / radius.millimetres());
                Curve::arc(from.start(), radius, side, turn)
            }
            Shape::Clothoid { .. } | Shape::Bezier(_) => return None,
        };
        let curve = curve.ok()?;
        Some(if is_from_end {
            Self {
                curve: curve.reversed(),
                ..self
            }
        } else {
            Self {
                curve,
                end: None,
                ..self
            }
        })
    }
}

impl TrackPlan {
    /// The open end of an unlocked piece of free or flex track that lies within `reach` of
    /// `point`, by which the user can bend it.
    #[must_use]
    pub fn handle_near(&self, id: ObjectId, point: DVec2, reach: Length) -> Option<EndpointIndex> {
        let piece = self.piece(id)?;
        let is_bent = matches!(piece.source, Source::Free | Source::Flex(_));
        if !is_bent || !self.is_editable(id) || piece.curves().len() != 1 {
            return None;
        }
        let ends = self.open_ends_of(id);
        let ends = ends.map(|(end, at)| (end.index, at.position.distance(point)));
        let near = ends.filter(|(_, distance)| *distance <= reach.millimetres());
        let nearest = near.min_by(|(_, one), (_, other)| one.total_cmp(other));
        nearest.map(|(index, _)| index)
    }

    /// The track that a piece becomes when its endpoint `moved` goes to `point`.
    ///
    /// The other end stays and keeps its direction, unless the piece is a straight that joins
    /// nothing, which then turns about it. Snapping and `minimum` work as in [`draw`](Self::draw).
    ///
    /// # Errors
    ///
    /// The error says why there is no such track.
    pub fn bend_to(
        &self,
        moved: EndpointRef,
        point: DVec2,
        reach: Length,
        minimum: Option<Length>,
    ) -> Result<DrawnTrack, Undrawn> {
        let piece = self.piece(moved.piece).ok_or(Undrawn::NoWay)?;
        let curves = piece.curves();
        let [curve] = curves.as_slice() else {
            return Err(Undrawn::NoWay);
        };
        let is_start = moved.index.0 == 0;
        let fixed = EndpointIndex(usize::from(is_start));
        let from = if is_start {
            curve.end().reversed()
        } else {
            curve.start()
        };
        let joined = self.connected(EndpointRef {
            index: fixed,
            ..moved
        });
        let ends = self.open_endpoints().filter(|(end, at)| {
            let is_near = at.position.distance(point) <= reach.millimetres();
            is_near && end.piece != moved.piece && self.is_editable(end.piece)
        });
        let target = ends.min_by(|(_, one), (_, other)| {
            let distance = |at: &DVec2| at.distance(point);
            distance(&one.position).total_cmp(&distance(&other.position))
        });
        let turns = joined.is_none() && curve.shape() == Shape::Straight;
        let drawn = match target {
            Some((_, end)) => curve_between(from, end, minimum).ok(),
            None if turns => Curve::between(from.position, point).ok(),
            None => curve_towards(from, point, reach, minimum),
        };
        let drawn = drawn.ok_or(Undrawn::NoWay)?;
        if !keeps(&drawn, minimum) {
            return Err(Undrawn::TooTight);
        }
        let target = target.map(|(end, _)| end);
        Ok(if is_start {
            DrawnTrack {
                curve: drawn.reversed(),
                start: target,
                end: joined,
            }
        } else {
            DrawnTrack {
                curve: drawn,
                start: joined,
                end: target,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Placement;
    use spwk_geometry::api::Pose;
    use spwk_geometry::api::Side;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::placing::NewPiece;
    use crate::test_track::after;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::mm;
    use crate::test_track::straights;
    use crate::test_track::with;

    const REACH: Length = Length::from_millimetres(5.0);

    /// A straight from the origin to 100 mm, a free curve or straight behind it, which is piece
    /// `id(9)`, and nothing else.
    fn with_free(curve: Curve) -> TrackPlan {
        let plan = line_of(1);
        let layer = plan.layers()[0].id;
        let edit = plan.place([NewPiece::free(curve, layer)], id(9), Tolerance::default());
        after(&plan, &edit.unwrap())
    }

    fn end(index: usize) -> EndpointRef {
        EndpointRef {
            piece: id(9),
            index: EndpointIndex(index),
        }
    }

    #[test]
    fn a_typed_length_is_measured_from_the_joined_end() {
        let plan = line_of(1);
        let (_, open) = plan.open_endpoints().last().unwrap();
        let far = open.position + DVec2::new(80.0, 40.0);
        for (from, to) in [(open.position, far), (far, open.position)] {
            let drawn = plan.draw(from, to, REACH, None).unwrap();
            let longer = drawn.with_length(mm(50.0)).unwrap();
            assert!((longer.curve.length() - mm(50.0)).abs() < mm(1e-6));
            let joined = [longer.curve.start(), longer.curve.end()];
            let distance = |at: &Pose| at.position.distance(open.position);
            assert!(joined.iter().any(|at| distance(at) < 1e-6));
            assert_eq!(longer.start.is_some(), drawn.start.is_some());
        }
    }

    #[test]
    fn a_free_straight_turns_and_a_joined_one_bends() {
        let away = Curve::between(DVec2::new(500.0, 0.0), DVec2::new(600.0, 0.0)).unwrap();
        let point = DVec2::new(580.0, 60.0);
        let drawn = with_free(away).bend_to(end(1), point, REACH, None).unwrap();
        assert_eq!(drawn.curve.shape(), Shape::Straight);
        assert!(drawn.curve.end().position.distance(point) < 1e-6);
        assert_eq!(drawn.curve.start().position, DVec2::new(500.0, 0.0));

        let plan = line_of(1);
        let (_, open) = plan.open_endpoints().last().unwrap();
        let plan = with_free(Curve::straight(open, mm(100.0)).unwrap());
        let point = open.position + open.tangent() * 80.0 + open.left() * 30.0;
        let drawn = plan.bend_to(end(1), point, REACH, None).unwrap();
        assert!(matches!(drawn.curve.shape(), Shape::Arc { .. }));
        assert!(drawn.start.is_some());
        assert!(drawn.curve.end().position.distance(point) < 1e-6);
        let tight = plan.bend_to(end(1), point, REACH, Some(mm(900.0))).unwrap();
        assert!((tight.curve.tightest().radius().unwrap() - mm(900.0)).abs() < mm(1e-6));
    }

    #[test]
    fn the_first_end_moves_as_the_last_one_does() {
        let start = Pose::new(DVec2::new(500.0, 0.0), Angle::ZERO);
        let arc = Curve::arc(start, mm(300.0), Side::Left, Angle::from_degrees(30.0)).unwrap();
        let point = DVec2::new(480.0, -10.0);
        let drawn = with_free(arc).bend_to(end(0), point, REACH, None).unwrap();
        assert!(drawn.curve.start().position.distance(point) < 1e-6);
        assert!(drawn.curve.end().position.distance(arc.end().position) < 1e-6);
        let turn = drawn.curve.end().direction - arc.end().direction;
        assert!(turn.normalised().degrees().abs() < 1e-6);
    }

    #[test]
    fn only_open_ends_of_bent_track_are_handles() {
        let plan = line_of(1);
        let (_, open) = plan.open_endpoints().last().unwrap();
        let plan = with_free(Curve::straight(open, mm(100.0)).unwrap());
        let far = open.position + open.tangent() * 100.0;
        assert_eq!(plan.handle_near(id(9), far, REACH), Some(EndpointIndex(1)));
        assert_eq!(plan.handle_near(id(9), open.position, REACH), None);
        let layer = plan.layers()[0].id;
        let article = &straights(&[100.0])[0];
        let whole = NewPiece::of_article(article, Placement::IDENTITY, layer);
        let plan = with(&TrackPlan::default(), [whole]);
        assert_eq!(plan.handle_near(id(1), DVec2::ZERO, REACH), None);
    }
}
