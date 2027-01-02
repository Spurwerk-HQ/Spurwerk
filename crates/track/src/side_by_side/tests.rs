// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use proptest::prelude::*;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::Value;

use super::*;
use crate::placing::NewPiece;
use crate::test_track::line_of;
use crate::test_track::mm;
use crate::test_track::turnout;
use crate::test_track::with;

const LEAD: EndpointIndex = EndpointIndex(0);

fn straight(length: f64) -> TrackGeometry {
    let length = Value::plain(mm(length));
    Measures::Straight { length }.geometry().unwrap()
}

fn curve(radius: f64) -> TrackGeometry {
    let measures = Measures::Curve {
        radius: Value::plain(mm(radius)),
        angle: Value::plain(Angle::from_degrees(30.0)),
    };
    measures.geometry().unwrap()
}

fn system() -> TrackDistances {
    TrackDistances::new(Some(mm(62.0)), [500.0, 360.0, 422.0, 360.0].map(mm))
}

/// A plan with an arc of 30° to the left from the origin.
fn with_arc(radius: f64) -> TrackPlan {
    let plan = TrackPlan::default();
    let start = Pose::new(DVec2::ZERO, Angle::ZERO);
    let arc = Curve::arc(start, mm(radius), Side::Left, Angle::from_degrees(30.0));
    let layer = plan.layers()[0].id;
    with(&plan, vec![NewPiece::free(arc.unwrap(), layer)])
}

fn centre(curve: &Curve) -> DVec2 {
    let bend = curve.tightest();
    let radius = bend.radius().unwrap().millimetres() * bend.side().unwrap().sign();
    curve.start().position + curve.start().left() * radius
}

#[test]
fn a_straight_lies_at_the_distance_of_the_system_with_its_ends_beside() {
    let plan = line_of(3);
    let held = Placement::new(DVec2::new(104.0, -58.0), Angle::from_degrees(8.0));
    let snap = plan.snap_beside(&straight(100.0), LEAD, held, &system(), mm(10.0));
    let snap = snap.unwrap();
    let start = snap.placement.pose(Pose::new(DVec2::ZERO, Angle::ZERO));
    assert!(start.position.distance(DVec2::new(100.0, -62.0)) < 1e-9);
    assert!(start.direction.radians().abs() < 1e-9);
    assert_eq!(snap.distance, mm(62.0));
}

#[test]
fn nothing_lies_beside_track_that_is_too_far_or_ends_before() {
    let plan = line_of(1);
    let snap = |x, y| {
        let held = Placement::new(DVec2::new(x, y), Angle::ZERO);
        plan.snap_beside(&straight(100.0), LEAD, held, &system(), mm(10.0))
    };
    assert!(snap(3.0, 60.0).is_some());
    assert_eq!(snap(0.0, 40.0), None);
    assert_eq!(snap(130.0, 62.0), None);
    let held = Placement::new(DVec2::new(0.0, 62.0), Angle::ZERO);
    assert_eq!(
        plan.snap_beside(&turnout(), LEAD, held, &system(), mm(10.0)),
        None
    );
    let unknown = TrackDistances::default();
    let shape = straight(100.0);
    assert_eq!(
        plan.snap_beside(&shape, LEAD, held, &unknown, mm(10.0)),
        None
    );
}

#[test]
fn only_the_next_radius_lies_beside_a_curve() {
    let plan = with_arc(422.0);
    for (radius, start) in [(360.0, 62.0), (500.0, -78.0)] {
        let held = Placement::new(DVec2::new(3.0, start + 4.0), Angle::from_degrees(-5.0));
        let snap = plan.snap_beside(&curve(radius), LEAD, held, &system(), mm(10.0));
        let snap = snap.unwrap();
        let laid = curve(radius).curves()[0].placed(snap.placement);
        assert!(centre(&laid).distance(DVec2::new(0.0, 422.0)) < 1e-6);
        assert!(laid.start().position.distance(DVec2::new(0.0, start)) < 1e-6);
        assert!((snap.distance.millimetres() - start.abs()).abs() < 1e-9);
    }
    let held = Placement::new(DVec2::new(0.0, 140.0), Angle::ZERO);
    let beyond = with_arc(500.0);
    let snap = beyond.snap_beside(&curve(360.0), LEAD, held, &system(), mm(10.0));
    assert_eq!(snap, None);
}

proptest! {
    #[test]
    fn a_curve_beside_a_curve_has_its_centre(
        along in 0.0_f64..30.0, away in -9.0..9.0, turn in -90.0..90.0, lead in 0_usize..2,
    ) {
        let plan = with_arc(422.0);
        let centre_of_plan = DVec2::new(0.0, 422.0);
        let shape = curve(360.0);
        let lead = EndpointIndex(lead);
        let direction = DVec2::from_angle((along - 90.0).to_radians());
        let point = centre_of_plan + direction * (360.0 + away);
        let turned = Placement::new(DVec2::ZERO, Angle::from_degrees(turn));
        let end = turned.pose(shape.endpoint(lead).unwrap()).position;
        let held = turned.then(Placement::new(point - end, Angle::ZERO));
        if let Some(snap) = plan.snap_beside(&shape, lead, held, &system(), mm(10.0)) {
            let laid = shape.curves()[0].placed(snap.placement);
            prop_assert!(centre(&laid).distance(centre_of_plan) < 1e-6);
            let end = snap.placement.pose(shape.endpoint(lead).unwrap()).position;
            prop_assert!(end.distance(point) <= 10.0 + 1e-9);
        }
    }
}
