// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use proptest::prelude::*;

use super::*;
use crate::intersection::Crossing;
use crate::intersection::crossings;
use crate::reach::FARTHEST;

const TOLERANCE: f64 = 0.01;

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

fn pose(x: f64, y: f64, degrees: f64) -> Pose {
    Pose::new(DVec2::new(x, y), Angle::from_degrees(degrees))
}

fn assert_same(left: Pose, right: Pose, precision: f64) {
    assert!(
        left.position.abs_diff_eq(right.position, precision),
        "{left:?} {right:?}"
    );
    assert!(
        left.tangent().abs_diff_eq(right.tangent(), precision),
        "{left:?} {right:?}"
    );
}

fn poses() -> impl Strategy<Value = Pose> {
    (-1e4..1e4, -1e4..1e4, -180.0..180.0).prop_map(|(x, y, degrees)| pose(x, y, degrees))
}

fn curvatures() -> impl Strategy<Value = Curvature> {
    (-0.01..0.01).prop_map(Curvature::per_millimetre)
}

fn curves() -> impl Strategy<Value = Curve> {
    let straight =
        (poses(), 1.0..2e3).prop_map(|(start, length)| Curve::straight(start, mm(length)).unwrap());
    let arc = (poses(), 100.0..2e3, any::<bool>(), 1.0..350.0).prop_map(
        |(start, radius, is_left, degrees)| {
            let side = if is_left { Side::Left } else { Side::Right };
            Curve::arc(start, mm(radius), side, Angle::from_degrees(degrees)).unwrap()
        },
    );
    let clothoid =
        (poses(), 10.0..1e3, curvatures(), curvatures()).prop_map(|(start, length, from, to)| {
            Curve::clothoid(start, mm(length), from, to).unwrap()
        });
    let bezier = (poses(), 100.0..500.0, 100.0..500.0, -60.0..60.0).prop_map(
        |(start, first, second, degrees)| {
            let turned = Angle::from_degrees(degrees);
            let middle = start.position + start.tangent() * first;
            let next = Pose::new(middle, start.direction + turned);
            let end = Pose::new(middle + next.tangent() * second, next.direction + turned);
            Curve::bezier(Bezier([
                start.position,
                middle,
                end.position,
                end.position + end.tangent() * second,
            ]))
            .unwrap()
        },
    );
    prop_oneof![straight, arc, clothoid, bezier]
}

proptest! {
    #[test]
    fn the_curve_moves_along_its_direction(curve in curves(), share in 0.01..0.99) {
        const STEP: f64 = 1e-3;
        let along = curve.length() * share;
        let before = curve.pose_at(along - mm(STEP)).position;
        let after = curve.pose_at(along + mm(STEP)).position;
        let way = (after - before) / (2.0 * STEP);
        prop_assert!(way.abs_diff_eq(curve.pose_at(along).tangent(), 1e-3), "{way:?}");
    }

    #[test]
    fn reversing_swaps_the_ends(curve in curves()) {
        let reversed = curve.reversed();
        assert_same(reversed.start(), curve.end().reversed(), 1e-6);
        assert_same(reversed.end(), curve.start().reversed(), 1e-6);
        assert!((reversed.length() - curve.length()).abs().millimetres() < 1e-6);
    }

    #[test]
    fn two_parts_make_the_whole(curve in curves(), share in 0.1..0.9) {
        let cut = curve.length() * share;
        let first = curve.part(Length::ZERO, cut).unwrap();
        let second = curve.part(cut, curve.length()).unwrap();
        assert_same(first.start(), curve.start(), 1e-6);
        assert_same(first.end(), second.start(), 1e-5);
        assert_same(second.end(), curve.end(), 1e-5);
        let sum = first.length() + second.length();
        assert!((sum - curve.length()).abs().millimetres() < 1e-5);
    }

    #[test]
    fn a_placed_curve_passes_the_placed_points(
        curve in curves(), at in poses(), is_mirrored in any::<bool>(), share in 0.0..1.0,
    ) {
        let placement = Placement::new(at.position, at.direction);
        let placement = if is_mirrored { placement.mirrored() } else { placement };
        let along = curve.length() * share;
        let placed = curve.placed(placement);
        assert_same(placed.pose_at(along), placement.pose(curve.pose_at(along)), 1e-5);
    }

    #[test]
    fn the_nearest_place_to_a_point_beside_the_curve_is_beside_it(
        curve in curves(), share in 0.05..0.95, distance in -5.0..5.0,
    ) {
        let place = curve.pose_at(curve.length() * share);
        let point = place.shifted(mm(distance)).position;
        let nearest = curve.nearest(point);
        prop_assert!(nearest.distance.millimetres() <= distance.abs() + 1e-6);
        let gap = nearest.pose.position.distance(point);
        prop_assert!((gap - nearest.distance.millimetres()).abs() < 1e-9);
    }

    #[test]
    fn the_polyline_and_the_bounds_hold_the_curve(curve in curves(), share in 0.0..1.0) {
        let point = curve.pose_at(curve.length() * share).position;
        prop_assert!(curve.bounds().contains(point));
        let points = curve.polyline(mm(TOLERANCE));
        let gap = points
            .windows(2)
            .map(|pair| distance_to_segment(point, pair[0], pair[1]))
            .fold(f64::INFINITY, f64::min);
        prop_assert!(gap <= TOLERANCE * 1.01, "{gap}");
    }

    #[test]
    fn a_parallel_keeps_its_distance(curve in curves(), distance in -40.0..40.0, share in 0.0..1.0) {
        let parallels = curve.parallel(mm(distance), mm(TOLERANCE)).unwrap();
        let point = curve.pose_at(curve.length() * share).shifted(mm(distance)).position;
        let gap = parallels
            .iter()
            .map(|parallel| parallel.nearest(point).distance.millimetres())
            .fold(f64::INFINITY, f64::min);
        prop_assert!(gap <= TOLERANCE, "{gap}");
    }

    #[test]
    fn a_straight_across_the_curve_crosses_it(
        curve in curves(), share in 0.05..0.95, degrees in 30.0..150.0,
    ) {
        let place = curve.pose_at(curve.length() * share);
        let across = Pose::new(place.position, place.direction + Angle::from_degrees(degrees));
        let start = Pose::new(place.position - across.tangent() * 3.0, across.direction);
        let line = Curve::straight(start, mm(5.0)).unwrap();
        let found = crossings(&curve, &line);
        let gap = |crossing: &Crossing| crossing.position.distance(place.position);
        prop_assert!(found.iter().any(|crossing| gap(crossing) < 1e-3), "{found:?}");
        for crossing in &found {
            for curve in [&curve, &line] {
                prop_assert!(curve.nearest(crossing.position).distance < mm(1e-3));
            }
        }
    }

    #[test]
    fn beziers_follow_the_curve(curve in curves(), share in 0.0..1.0) {
        let point = curve.pose_at(curve.length() * share).position;
        let gap = curve
            .beziers(mm(TOLERANCE))
            .unwrap()
            .into_iter()
            .map(|bezier| Curve::bezier(bezier).unwrap().nearest(point).distance.millimetres())
            .fold(f64::INFINITY, f64::min);
        prop_assert!(gap <= TOLERANCE, "{gap}");
    }
}

/// How far the curve strays at most from its Béziers, looked at in many places.
fn greatest_gap(curve: &Curve) -> f64 {
    const PLACES: u32 = 400;
    let beziers = curve.beziers(mm(TOLERANCE)).unwrap().into_iter();
    let beziers: Vec<_> = beziers.map(|one| Curve::bezier(one).unwrap()).collect();
    let gap = |place: u32| {
        let share = f64::from(place) / f64::from(PLACES);
        let point = curve.pose_at(curve.length() * share).position;
        let gaps = beziers.iter().map(|bezier| bezier.nearest(point).distance);
        gaps.map(Length::millimetres).fold(f64::INFINITY, f64::min)
    };
    (0..=PLACES).map(gap).fold(0.0, f64::max)
}

/// Where its bend changes sides, a Bézier strays most in the middle.
#[test]
fn beziers_follow_a_curve_that_bends_to_both_sides() {
    for (length, from, to) in [
        (
            547.084_338_546_341_1,
            -0.001_145_977_453_019_18,
            0.004_774_855_453_574_345,
        ),
        (
            80.576_994_211_436_95,
            -0.009_368_122_108_756_538,
            0.006_208_691_190_750_291,
        ),
    ] {
        let [from, to] = [from, to].map(Curvature::per_millimetre);
        let curve = Curve::clothoid(Pose::default(), mm(length), from, to).unwrap();
        let gap = greatest_gap(&curve);
        assert!(gap <= TOLERANCE, "{length}: {gap}");
    }
}

fn distance_to_segment(point: DVec2, start: DVec2, end: DVec2) -> f64 {
    let way = end - start;
    let share = ((point - start).dot(way) / way.length_squared()).clamp(0.0, 1.0);
    point.distance(start + way * share)
}

#[test]
fn a_quarter_circle_ends_where_it_should() {
    let quarter = Angle::from_degrees(90.0);
    let curve = Curve::arc(Pose::default(), mm(100.0), Side::Left, quarter).unwrap();
    assert_same(curve.end(), pose(100.0, 100.0, 90.0), 1e-9);
    let Shape::Arc {
        radius,
        side,
        angle,
    } = curve.shape()
    else {
        panic!("{:?}", curve.shape());
    };
    assert!((radius.millimetres() - 100.0).abs() < 1e-9);
    assert_eq!(side, Side::Left);
    assert!((angle.degrees() - 90.0).abs() < 1e-9);
}

/// With the curvature `πs` from 0 to 1 a clothoid ends at the Fresnel integrals of 1:
/// C(1) = 0.779 893 400 376 822 8, S(1) = 0.438 259 147 390 354 8 (DLMF 7.2).
#[test]
fn a_clothoid_follows_the_fresnel_integrals() {
    let curvature = Curvature::per_millimetre(PI);
    let curve = Curve::clothoid(Pose::default(), mm(1.0), Curvature::STRAIGHT, curvature).unwrap();
    let end = curve.end();
    assert!((end.position.x - 0.779_893_400_376_822_8).abs() < 1e-14);
    assert!((end.position.y - 0.438_259_147_390_354_8).abs() < 1e-14);
    assert!((end.direction.degrees() - 90.0).abs() < 1e-9);
}

#[test]
fn a_wide_arc_equals_a_straight() {
    let nearly = Curvature::per_millimetre(1e-15);
    let arc = Curve::clothoid(Pose::default(), mm(1000.0), nearly, nearly).unwrap();
    assert_same(arc.end(), pose(1000.0, 0.0, 0.0), 1e-8);
}

#[test]
fn the_tightest_place_of_a_clothoid_is_one_of_its_ends() {
    let tight = Curvature::from_radius(mm(300.0), Side::Right);
    let curve = Curve::clothoid(Pose::default(), mm(200.0), Curvature::STRAIGHT, tight).unwrap();
    assert_eq!(curve.tightest(), tight);
    assert_eq!(curve.reversed().tightest(), -tight);
}

#[test]
fn finds_the_nearest_winding_of_a_spiral() {
    let tight = Curvature::from_radius(mm(20.0), Side::Left);
    let spiral = Curve::clothoid(Pose::default(), mm(1000.0), Curvature::STRAIGHT, tight).unwrap();
    for step in 1..100 {
        let place = spiral.pose_at(mm(f64::from(step) * 10.0));
        let nearest = spiral.nearest(place.shifted(mm(0.05)).position);
        assert!(nearest.distance.millimetres() <= 0.05 + 1e-9, "{step}");
    }
}

#[test]
fn a_bezier_with_handles_on_its_ends_has_directions() {
    let end = DVec2::new(30.0, 40.0);
    let curve = Curve::bezier(Bezier([DVec2::ZERO, DVec2::ZERO, end, end])).unwrap();
    let direction = end.normalize();
    assert!(curve.start().tangent().abs_diff_eq(direction, 1e-9));
    assert!(curve.end().tangent().abs_diff_eq(direction, 1e-9));
    assert!((curve.length().millimetres() - 50.0).abs() < 1e-6);
}

#[test]
fn refuses_what_makes_no_curve() {
    let start = Pose::default();
    let side = Side::Left;
    let half = Angle::HALF_TURN;
    let straight = |length| Curve::straight(start, mm(length));
    assert_eq!(straight(0.0), Err(GeometryError::NoLength));
    assert_eq!(straight(-1.0), Err(GeometryError::NoLength));
    assert_eq!(straight(f64::NAN), Err(GeometryError::NotFinite));
    let arc = |radius, angle| Curve::arc(start, mm(radius), side, angle);
    assert_eq!(arc(0.0, half), Err(GeometryError::NoRadius));
    assert_eq!(arc(10.0, half * 100.0), Err(GeometryError::TooManyTurns));
    let points = Bezier([DVec2::ONE; 4]);
    assert_eq!(Curve::bezier(points), Err(GeometryError::NoLength));
    let inside = arc(100.0, half).unwrap().parallel(mm(100.0), mm(TOLERANCE));
    assert_eq!(inside, Err(GeometryError::BeyondCentre));
    let outside = straight(10.0).unwrap().part(mm(5.0), mm(11.0));
    assert_eq!(outside, Err(GeometryError::OutsideCurve));
}

#[test]
fn a_curve_stays_within_reach() {
    let far = FARTHEST.millimetres();
    let straight = |x, length| Curve::straight(pose(x, 0.0, 0.0), mm(length));
    assert!(straight(far, far).is_ok());
    assert_eq!(straight(0.0, far + 0.1), Err(GeometryError::OutOfReach));
    assert_eq!(straight(-far - 0.1, 10.0), Err(GeometryError::OutOfReach));
    let bezier = |points: [(f64, f64); 4]| Curve::bezier(Bezier(points.map(DVec2::from)));
    let flat = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (far / 2.0, 0.0)];
    assert!(bezier(flat).is_ok());
    for points in [
        [(-far, 0.0), (0.0, 0.0), (0.0, 0.0), (far, 0.0)],
        [(0.0, 0.0), (1e308, 1e308), (-1e308, 1e308), (0.0, 0.0)],
        [
            (1.1e308, -5e307),
            (8e307, 0.0),
            (0.0, 377_000.0),
            (9e199, 0.0),
        ],
        [(0.0, 0.0), (1e160, 3e160), (-2e160, 1e160), (1e160, 0.0)],
    ] {
        assert_eq!(bezier(points), Err(GeometryError::OutOfReach), "{points:?}");
    }
}

#[test]
fn a_radius_is_finite() {
    let nearly = Curvature::per_millimetre(1e-310);
    let arc = Curve::clothoid(Pose::default(), mm(100.0), nearly, nearly);
    assert_eq!(arc, Err(GeometryError::NotFinite));
}

#[test]
fn a_part_of_a_curve_has_a_length() {
    let points = [DVec2::ZERO, DVec2::X, DVec2::X * 2.0, DVec2::X * 3.0];
    let bezier = Curve::bezier(Bezier(points)).unwrap();
    let straight = Curve::straight(Pose::default(), mm(3.0)).unwrap();
    for curve in [bezier, straight] {
        let short = curve.part(mm(1.0), mm(1.0 + 1e-9));
        assert_eq!(short, Err(GeometryError::NoLength));
        assert!(curve.part(mm(1.0), mm(1.0 + 1e-3)).is_ok());
    }
}

#[test]
fn a_straight_and_an_arc_have_exact_bounds() {
    let straight = Curve::straight(pose(10.0, 20.0, 0.0), mm(230.0)).unwrap();
    assert!(
        straight
            .bounds()
            .size()
            .abs_diff_eq(DVec2::new(230.0, 0.0), 1e-5)
    );
    for side in [Side::Left, Side::Right] {
        let half = Curve::arc(
            pose(0.0, 0.0, 0.0),
            mm(400.0),
            side,
            Angle::from_degrees(180.0),
        );
        let size = half.unwrap().bounds().size();
        assert!(size.abs_diff_eq(DVec2::new(400.0, 800.0), 1e-5), "{size}");
    }
    let from_south_west = Curve::arc(
        pose(0.0, 0.0, 45.0),
        mm(400.0),
        Side::Right,
        Angle::from_degrees(90.0),
    );
    let size = from_south_west.unwrap().bounds().size();
    let half = 45_f64.to_radians();
    let expected = DVec2::new(800.0 * half.sin(), 400.0 * (1.0 - half.cos()));
    assert!(size.abs_diff_eq(expected, 1e-5), "{size}");
}
