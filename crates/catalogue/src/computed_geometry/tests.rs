// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests of the geometry that measures fix.

use proptest::prelude::*;

use super::*;
use crate::test_measures;
use crate::test_measures::degrees;
use crate::test_measures::mm;
use crate::track_geometry::EndpointIndex;

type EndNumbers = (Option<usize>, Option<usize>);

fn names(geometry: &TrackGeometry) -> Vec<&str> {
    let positions = geometry.positions().iter();
    positions.map(|position| position.name.as_str()).collect()
}

/// The endpoints between which each way leads.
fn ways(geometry: &TrackGeometry) -> Vec<EndNumbers> {
    let number = |end: Option<EndpointIndex>| end.map(|end| end.0);
    let routes = geometry.routes();
    routes
        .map(|way| (number(way.from()), number(way.to())))
        .collect()
}

fn between(from: usize, to: usize) -> EndNumbers {
    (Some(from), Some(to))
}

#[test]
fn a_turnout_has_two_ways_from_one_end() {
    let geometry = test_measures::turnout(Side::Right).geometry().unwrap();
    assert_eq!(names(&geometry), [STRAIGHT_ON, DIVERGING]);
    assert_eq!(ways(&geometry), [between(0, 1), between(0, 2)]);
    let branch = geometry.endpoints()[2];
    let (sine, cosine) = 20.0_f64.to_radians().sin_cos();
    let expected = DVec2::new(500.0_f64.mul_add(sine, 10.0), -500.0 * (1.0 - cosine));
    assert!(branch.position.abs_diff_eq(expected, 1e-6));
    assert!((branch.direction.degrees() + 20.0).abs() < 1e-9);
}

#[test]
fn both_ways_of_a_curved_turnout_curve_to_one_side() {
    let geometry = test_measures::curved_turnout().geometry().unwrap();
    assert_eq!(names(&geometry), [OUTER, INNER]);
    assert_eq!(ways(&geometry), [between(0, 1), between(0, 2)]);
    let [_, outer, inner] = *geometry.endpoints() else {
        panic!("three ends")
    };
    assert_eq!(outer.direction, inner.direction);
    let offset = outer.position - inner.position;
    assert!(offset.abs_diff_eq(DVec2::new(60.0, 0.0), 1e-6));
}

#[test]
fn the_tracks_of_a_crossing_share_their_middle() {
    let geometry = test_measures::crossing(Side::Left).geometry().unwrap();
    assert_eq!(ways(&geometry), [between(0, 1), between(2, 3)]);
    let ends = geometry.endpoints();
    let middle = (ends[2].position + ends[3].position) * 0.5;
    assert!(middle.abs_diff_eq(DVec2::new(100.0, 0.0), 1e-6));
    assert!(ends[3].position.y > 0.0);
    let right = test_measures::crossing(Side::Right).geometry().unwrap();
    assert!(right.endpoints()[3].position.y < 0.0);
}

#[test]
fn a_slip_leads_from_one_track_to_the_other() {
    let single = test_measures::slip(SlipKind::Single).geometry().unwrap();
    assert_eq!(names(&single), [CROSSING, SLIPPING]);
    let straight = [between(0, 1), between(2, 3)];
    assert_eq!(ways(&single), [&straight[..], &[between(0, 3)]].concat());
    let double = test_measures::slip(SlipKind::Double).geometry().unwrap();
    let slips = [between(0, 3), between(2, 1)];
    assert_eq!(ways(&double), [straight, slips].concat());
}

#[test]
fn a_slip_needs_room_for_its_curves() {
    let slip = Measures::Slip {
        kind: SlipKind::Double,
        length: mm(200.0),
        angle: degrees(15.0),
        radius: mm(800.0),
    };
    assert_eq!(slip.geometry(), Err(MeasuresError::Contradiction));
}

#[test]
fn a_turntable_has_exits_all_round() {
    let geometry = test_measures::turntable().geometry().unwrap();
    assert_eq!(geometry.endpoints().len(), 48);
    assert_eq!(geometry.positions().len(), 24);
    assert_eq!(names(&geometry)[..2], ["1", "2"]);
    let centre = DVec2::new(150.0, 0.0);
    for end in geometry.endpoints() {
        let outwards = (end.position - centre).normalize();
        assert!(outwards.abs_diff_eq(end.tangent(), 1e-6));
        assert!((end.position.distance(centre) - 150.0).abs() < 1e-5);
    }
}

#[test]
fn a_turntable_divides_the_circle_evenly() {
    for division in [7.0, 0.0, -7.5, 0.1, f64::NAN] {
        let table = Measures::Turntable {
            diameter: mm(300.0),
            division: degrees(division),
        };
        assert_eq!(table.geometry(), Err(MeasuresError::Contradiction));
    }
}

#[test]
fn a_transfer_table_joins_facing_tracks() {
    let geometry = test_measures::transfer_table().geometry().unwrap();
    assert_eq!(
        ways(&geometry),
        [between(0, 1), between(2, 3), between(4, 5), between(6, 7)]
    );
    assert_eq!(geometry.endpoints()[7].position, DVec2::new(300.0, 180.0));
}

#[test]
fn an_unknown_measure_gives_no_geometry() {
    let curve = Measures::Curve {
        radius: mm(360.0),
        angle: Value::Unknown,
    };
    assert_eq!(curve.geometry(), Err(MeasuresError::Open));
    assert_eq!(Measures::Other.geometry(), Err(MeasuresError::Open));
}

#[test]
fn parallel_tracks_do_not_cross() {
    for angle in [0.0, 180.0] {
        let crossing = Measures::Crossing {
            length: mm(200.0),
            crossing_length: mm(200.0),
            angle: degrees(angle),
            side: Side::Left,
        };
        assert_eq!(crossing.geometry(), Err(MeasuresError::Contradiction));
    }
}

#[test]
fn every_end_belongs_to_a_way() {
    for measures in test_measures::all() {
        let geometry = measures.geometry().unwrap();
        for index in 0..geometry.endpoints().len() {
            let end = Some(EndpointIndex(index));
            let mut routes = geometry.routes();
            assert!(
                routes.any(|way| way.from() == end || way.to() == end),
                "{measures:?} {index}"
            );
        }
        let mut routes = geometry.routes();
        assert!(
            routes.all(|way| way.from().is_some() && way.to().is_some()),
            "{measures:?}"
        );
    }
}

proptest! {
    #[test]
    fn a_curve_ends_where_its_radius_and_angle_say(
        radius in 100.0..5_000.0,
        angle in 1.0..179.0,
    ) {
        let curve = Measures::Curve { radius: mm(radius), angle: degrees(angle) };
        let geometry = curve.geometry().unwrap();
        let end = geometry.endpoints()[1];
        let centre = DVec2::new(0.0, radius);
        prop_assert!((end.position.distance(centre) - radius).abs() < 1e-5);
        prop_assert!((end.direction.degrees() - angle).abs() < 1e-9);
    }

    #[test]
    fn the_curves_of_a_slip_join_its_straights(
        length in 100.0..400.0,
        angle in 5.0..40.0,
        radius in 100.0..2_000.0,
    ) {
        let slip = Measures::Slip {
            kind: SlipKind::Double,
            length: mm(length),
            angle: degrees(angle),
            radius: mm(radius),
        };
        match slip.geometry() {
            Ok(geometry) => {
                for way in geometry.routes() {
                    prop_assert!(way.from().is_some() && way.to().is_some());
                    for pair in way.curves().windows(2) {
                        let gap = pair[0].end().position.distance(pair[1].start().position);
                        prop_assert!(gap < 1e-4);
                    }
                }
            }
            Err(error) => {
                prop_assert_eq!(error, MeasuresError::Contradiction);
                let tangent = radius * (angle.to_radians() * 0.5).tan();
                prop_assert!(tangent > length * 0.5 - 1e-5);
            }
        }
    }
}
