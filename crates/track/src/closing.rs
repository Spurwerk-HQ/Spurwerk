// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Closing the gap between two open endpoints with new track or by moving track (R-TRK-8).

use std::collections::BTreeSet;

use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Tolerance;
use crate::drawing::curve_between;
use crate::drawing::keeps;
use crate::edit::Edit;
use crate::piece::EndpointRef;
use crate::placing::NewPiece;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

/// A turn smaller than this many radians is none.
const LEAST_TURN: f64 = 1e-9;

/// How new track leads from one endpoint to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeKind {
    /// One straight or one arc.
    Plain,
    /// A straight and an arc, the widest one that touches both directions.
    StraightAndArc,
    /// A curve that bends gradually.
    Bent,
}

impl BridgeKind {
    /// Every kind, the one that is easiest to build first.
    pub const ALL: [Self; 3] = [Self::Plain, Self::StraightAndArc, Self::Bent];
}

/// New track between two endpoints, not yet part of the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Bridge {
    /// How it leads there.
    pub kind: BridgeKind,
    /// Its curves, each of which begins where the one before ends.
    pub curves: Vec<Curve>,
}

impl Bridge {
    /// The smallest radius along the track, or `None` if it is straight.
    #[must_use]
    pub fn least_radius(&self) -> Option<Length> {
        let radii = self.curves.iter().filter_map(|one| one.tightest().radius());
        radii.min_by(Length::total_cmp)
    }

    /// The length of the track.
    #[must_use]
    pub fn length(&self) -> Length {
        self.curves.iter().map(Curve::length).sum()
    }
}

/// A movement of track that lets two endpoints meet.
#[derive(Clone, Debug, PartialEq)]
pub struct ClosingMove {
    /// The pieces that move, which are joined to each other but not to the other endpoint.
    pub pieces: BTreeSet<ObjectId>,
    /// Their movement.
    pub movement: Placement,
    /// How far the endpoint moves.
    pub gap: Length,
    /// How far the pieces turn.
    pub turn: Angle,
}

impl TrackPlan {
    /// Every kind of track that leads from one open endpoint to another without a kink and nowhere
    /// tighter than `minimum`.
    ///
    /// # Errors
    ///
    /// The refusal says why there is none.
    pub fn bridges(
        &self,
        one: EndpointRef,
        other: EndpointRef,
        minimum: Option<Length>,
        tolerance: Tolerance,
    ) -> Result<Vec<Bridge>, Refusal> {
        let (from, to) = (self.open_end(one)?, self.open_end(other)?);
        let bent = curve_between(from, to, minimum)?;
        let mut bridges = Vec::new();
        let kind = if matches!(bent.shape(), Shape::Bezier(_)) {
            bridges.extend(straight_and_arc(from, to, tolerance).map(|curves| Bridge {
                kind: BridgeKind::StraightAndArc,
                curves,
            }));
            BridgeKind::Bent
        } else {
            BridgeKind::Plain
        };
        let curves = vec![bent];
        bridges.push(Bridge { kind, curves });
        bridges.retain(|bridge| bridge.curves.iter().all(|curve| keeps(curve, minimum)));
        if bridges.is_empty() {
            return Err(Refusal::TooTight);
        }
        Ok(bridges)
    }

    /// Closes the gap between two open endpoints with free track of this kind.
    ///
    /// # Errors
    ///
    /// The refusal says why the endpoints stay apart.
    pub fn bridge(
        &self,
        [one, other]: [EndpointRef; 2],
        kind: BridgeKind,
        new_id: ObjectId,
        minimum: Option<Length>,
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        let layer = self.piece(one.piece).ok_or(Refusal::UnknownPiece)?.layer;
        let mut bridges = self.bridges(one, other, minimum, tolerance)?.into_iter();
        let bridge = bridges.find(|bridge| bridge.kind == kind);
        let curves = bridge.ok_or(Refusal::TooTight)?.curves.into_iter();
        self.place(
            curves.map(|curve| NewPiece::free(curve, layer)),
            new_id,
            tolerance,
        )
    }

    /// The movement that closes the gap between two open endpoints, if it is within `limit`. The
    /// smaller of the two groups of joined track moves, unless something in it is locked.
    #[must_use]
    pub fn closing_move(
        &self,
        one: EndpointRef,
        other: EndpointRef,
        limit: Tolerance,
    ) -> Option<ClosingMove> {
        let (first, second) = (self.open_end(one).ok()?, self.open_end(other).ok()?);
        if !limit.joins(first, second) {
            return None;
        }
        let group = self.connected_track([one.piece]);
        if group.contains(&other.piece) {
            return None;
        }
        let ways = [
            (group, first, second),
            (self.connected_track([other.piece]), second, first),
        ];
        let is_free = |pieces: &BTreeSet<ObjectId>| pieces.iter().all(|id| self.is_editable(*id));
        let ways = ways.into_iter().filter(|(pieces, ..)| is_free(pieces));
        let (pieces, own, target) = ways.min_by_key(|(pieces, ..)| pieces.len())?;
        let movement = Placement::aligning(own, target.reversed());
        Some(ClosingMove {
            pieces,
            movement,
            gap: Length::from_millimetres(own.position.distance(target.position)),
            turn: movement.rotation().normalised().abs(),
        })
    }

    /// The place of an endpoint that is not joined.
    fn open_end(&self, end: EndpointRef) -> Result<Pose, Refusal> {
        if self.is_connected(end) {
            return Err(Refusal::Connected);
        }
        self.endpoint(end).ok_or(Refusal::UnknownEndpoint)
    }
}

/// The straight and the arc that lead from one endpoint to another where the lines ahead of both
/// cross. The arc touches the nearer endpoint, which gives it the largest radius.
fn straight_and_arc(from: Pose, to: Pose, tolerance: Tolerance) -> Option<Vec<Curve>> {
    let (ahead, towards) = (from.tangent(), to.tangent());
    let crossing = ahead.perp_dot(towards);
    let gap = to.position - from.position;
    let own = gap.perp_dot(towards) / crossing;
    let other = gap.perp_dot(ahead) / crossing;
    if !(own.is_finite() && other.is_finite() && own > 0.0 && other > 0.0) {
        return None;
    }
    let turn = (to.reversed().direction - from.direction).normalised();
    if turn.abs().radians() < LEAST_TURN {
        return None;
    }
    let shorter = own.min(other);
    let radius = Length::from_millimetres(shorter / (turn.abs().radians() / 2.0).tan());
    let side = if turn > Angle::ZERO {
        Side::Left
    } else {
        Side::Right
    };
    let length = Length::from_millimetres((own - other).abs());
    let curves = if own > other {
        let straight = Curve::straight(from, length).ok()?;
        let arc = Curve::arc(straight.end(), radius, side, turn.abs()).ok()?;
        vec![straight, arc]
    } else {
        let arc = Curve::arc(from, radius, side, turn.abs()).ok()?;
        let straight = Curve::straight(arc.end(), length).ok()?;
        vec![arc, straight]
    };
    let end = curves.last()?.end();
    tolerance.joins(end, to).then_some(curves)
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use proptest::prelude::*;
    use spwk_catalogue::api::EndpointIndex;

    use super::*;
    use crate::test_track::id;

    const NO_TOLERANCE: Tolerance = Tolerance {
        gap: Length::from_millimetres(1e-6),
        kink: Angle::from_degrees(1e-6),
    };

    fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    fn end(piece: u64) -> EndpointRef {
        EndpointRef {
            piece: id(piece),
            index: EndpointIndex(1),
        }
    }

    /// Two straights of 100 mm that end at the given places, looking away from their pieces.
    fn ends_at(places: [Pose; 2]) -> TrackPlan {
        let mut plan = TrackPlan::default();
        let layer = plan.layers()[0].id;
        let pieces = places.map(|end| {
            let back = Curve::straight(end.reversed(), mm(100.0)).unwrap();
            NewPiece::free(back.reversed(), layer)
        });
        let edit = plan.place(pieces, id(1), NO_TOLERANCE).unwrap();
        plan.apply(&edit);
        plan
    }

    fn pose(x: f64, y: f64, degrees: f64) -> Pose {
        Pose::new(DVec2::new(x, y), Angle::from_degrees(degrees))
    }

    fn kinds(bridges: &[Bridge]) -> Vec<BridgeKind> {
        bridges.iter().map(|bridge| bridge.kind).collect()
    }

    #[test]
    fn ends_ahead_of_each_other_get_one_plain_curve() {
        for target in [pose(300.0, 0.0, 180.0), pose(200.0, 200.0, -90.0)] {
            let plan = ends_at([pose(0.0, 0.0, 0.0), target]);
            let bridges = plan.bridges(end(1), end(2), None, Tolerance::default());
            assert_eq!(kinds(&bridges.unwrap()), [BridgeKind::Plain]);
        }
    }

    #[test]
    fn ends_at_an_angle_offer_only_the_curves_that_keep_the_minimum_radius() {
        let plan = ends_at([pose(0.0, 0.0, 0.0), pose(400.0, 100.0, -90.0)]);
        let offered = |minimum: f64| {
            let minimum = Some(mm(minimum));
            plan.bridges(end(1), end(2), minimum, Tolerance::default())
        };
        let both = offered(50.0).unwrap();
        assert_eq!(kinds(&both), [BridgeKind::StraightAndArc, BridgeKind::Bent]);
        assert!((both[0].least_radius().unwrap() - mm(100.0)).abs() < mm(1e-6));
        let least = both[1].least_radius().unwrap();
        assert!(least < mm(100.0), "{least:?}");
        let one = offered(100.0).unwrap();
        assert_eq!(kinds(&one), [BridgeKind::StraightAndArc]);
        assert_eq!(offered(101.0), Err(Refusal::TooTight));
        let kind = BridgeKind::Bent;
        let ends = [end(1), end(2)];
        let refused = plan.bridge(ends, kind, id(3), Some(mm(100.0)), Tolerance::default());
        assert_eq!(refused, Err(Refusal::TooTight));
    }

    #[test]
    fn a_small_gap_closes_by_moving_the_smaller_group() {
        let mut plan = ends_at([pose(0.0, 0.0, 0.0), pose(3.0, 1.0, 178.0)]);
        let layer = plan.layers()[0].id;
        let more = Curve::between(DVec2::new(-200.0, 0.0), DVec2::new(-100.0, 0.0)).unwrap();
        let more = plan.place([NewPiece::free(more, layer)], id(3), Tolerance::default());
        plan.apply(&more.unwrap());

        let limit = Tolerance {
            gap: mm(5.0),
            kink: Angle::from_degrees(5.0),
        };
        let closing = plan.closing_move(end(1), end(2), limit).unwrap();
        assert_eq!(closing.pieces, [id(2)].into());
        assert!((closing.gap - mm(10.0_f64.sqrt())).abs() < mm(1e-9));
        assert!((closing.turn - Angle::from_degrees(2.0)).abs().degrees() < 1e-9);
        let edit = plan.move_pieces(&closing.pieces, closing.movement, NO_TOLERANCE);
        let mut closed = plan.clone();
        closed.apply(&edit.unwrap());
        assert_eq!(closed.connected(end(1)), Some(end(2)));

        let lock = plan.set_locked(&[id(2)].into(), true).unwrap();
        plan.apply(&lock);
        let closing = plan.closing_move(end(1), end(2), limit).unwrap();
        assert_eq!(closing.pieces, [id(1), id(3)].into());
        let narrow = Tolerance::default();
        assert_eq!(plan.closing_move(end(1), end(2), narrow), None);
    }

    proptest! {
        #[test]
        fn every_bridge_joins_both_ends_and_keeps_the_minimum(
            x in -1000.0..1000.0_f64,
            y in -1000.0..1000.0_f64,
            degrees in -180.0..180.0_f64,
            minimum in 1.0..500.0_f64,
        ) {
            prop_assume!(x.hypot(y) > 1.0);
            let plan = ends_at([pose(0.0, 0.0, 0.0), pose(x, y, degrees)]);
            let minimum = Some(mm(minimum));
            let tolerance = Tolerance::default();
            let Ok(bridges) = plan.bridges(end(1), end(2), minimum, tolerance) else {
                return Ok(());
            };
            for bridge in bridges {
                prop_assert!(bridge.curves.iter().all(|curve| keeps(curve, minimum)));
                let edit = plan.bridge([end(1), end(2)], bridge.kind, id(3), minimum, tolerance);
                let mut joined = plan.clone();
                joined.apply(&edit.unwrap());
                prop_assert!(joined.is_connected(end(1)) && joined.is_connected(end(2)));
            }
        }
    }
}
