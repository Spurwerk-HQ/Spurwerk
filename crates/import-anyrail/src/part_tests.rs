// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::f64::consts::TAU;

use glam::DVec2;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_testkit::api::check_fuzz_seed;

use crate::api::AnyrailLayoutImporter;
use crate::schema::Name;
use crate::schema::track;
use crate::test_archive::Edition;
use crate::test_archive::TestObject;
use crate::test_plan::BRANCH;
use crate::test_plan::LEFT;
use crate::test_plan::RADIUS;
use crate::test_plan::RIGHT;
use crate::test_plan::TestPlan;
use crate::test_plan::curve;
use crate::test_plan::end;
use crate::test_plan::part;
use crate::test_plan::step;
use crate::test_plan::straight;

/// The file of a plan of one part.
fn file(lines: [Vec<TestObject>; 3], ends: Vec<TestObject>, steps: Vec<TestObject>) -> Vec<u8> {
    let [straights, curves, gaps] = lines;
    let fields = vec![
        (Name::Straights, straights.into()),
        (Name::Curves, curves.into()),
        (Name::Gaps, gaps.into()),
        (Name::Ends, ends.into()),
        (Name::Steps, steps.into()),
    ];
    let plan = TestPlan {
        parts: vec![part("X-1", fields)],
        ..TestPlan::default()
    };
    Edition::LAST.file(&plan.object())
}

fn read(
    lines: [Vec<TestObject>; 3],
    ends: Vec<TestObject>,
    steps: Vec<TestObject>,
) -> ImportedLayout {
    AnyrailLayoutImporter
        .read(&file(lines, ends, steps))
        .unwrap()
}

/// The name of each position with the ends and the rounded length of each of its ways.
type Positions = Vec<(String, Vec<([Option<usize>; 2], f64)>)>;

#[track_caller]
fn positions(layout: &ImportedLayout) -> Positions {
    assert_eq!(layout.problems, []);
    let ImportedShape::Ways(geometry) = &layout.pieces[0].shape else {
        panic!("{layout:?}");
    };
    let positions = geometry.positions().iter().map(|position| {
        let ways = position.routes.iter().map(|route| {
            let ends = [route.from(), route.to()].map(|end| end.map(|end| end.0));
            (ends, route.length().millimetres().round())
        });
        (position.name.clone(), ways.collect())
    });
    positions.collect()
}

fn one(ways: &[([Option<usize>; 2], f64)]) -> Positions {
    vec![(String::new(), ways.to_vec())]
}

#[test]
fn ways_are_found_along_the_lines_and_end_at_the_ends() {
    // The branch leaves the straight 1 cm behind the tip and 0.4 mm beside it.
    let lines = [
        vec![straight([0.0, 0.0], [23.0, 0.0])],
        vec![curve([1.0, 0.04], RIGHT, RADIUS, BRANCH)],
        vec![],
    ];
    let [x, y] = [1.0 + RADIUS * BRANCH.sin(), -RADIUS * (1.0 - BRANCH.cos())];
    let ends = vec![
        end(0.0, 0.0, 0.0, LEFT),
        end(23.0, 0.0, 0.0, RIGHT),
        end(x, y, 0.0, RIGHT + BRANCH),
    ];
    let layout = read(lines, ends, vec![]);
    let found = positions(&layout);
    let branch = (10.0 * RADIUS * BRANCH + 10.0).round();
    let expected = [([Some(0), Some(1)], 230.0), ([Some(0), Some(2)], branch)];
    let expected = expected.into_iter().zip(1..);
    let expected: Vec<_> = expected
        .map(|(way, number): (_, usize)| (number.to_string(), vec![way]))
        .collect();
    assert_eq!(found, expected);
    let ImportedShape::Ways(geometry) = &layout.pieces[0].shape else {
        panic!("{layout:?}");
    };
    let tip = geometry.positions()[1].routes[0]
        .curves()
        .last()
        .unwrap()
        .end();
    assert!(tip.position.distance(DVec2::new(10.0 * x, -10.0 * y)) < 1e-6);
}

#[test]
fn ways_that_share_no_end_are_open_together() {
    let lines = [
        vec![
            straight([0.0, 0.0], [20.0, 0.0]),
            straight([10.0, 10.0], [10.0, -10.0]),
        ],
        vec![],
        vec![],
    ];
    let ends = vec![
        end(0.0, 0.0, 0.0, LEFT),
        end(20.0, 0.0, 0.0, RIGHT),
        end(10.0, 10.0, 0.0, LEFT + LEFT),
        end(10.0, -10.0, 0.0, 0.0),
    ];
    let found = positions(&read(lines, ends, vec![]));
    let ways = [([Some(0), Some(1)], 200.0), ([Some(2), Some(3)], 200.0)];
    assert_eq!(found, one(&ways));
}

#[test]
fn a_way_may_run_backwards_along_its_line() {
    let line = straight([0.0, 0.0], [20.0, 0.0]);
    let ends = [end(0.0, 0.0, 0.0, LEFT), end(20.0, 0.0, 0.0, RIGHT)];
    let [left, right] = &ends;
    let steps = vec![step([right, left], &line, 20.0)];
    let layout = read([vec![line], vec![], vec![]], ends.to_vec(), steps);
    assert_eq!(positions(&layout), one(&[([Some(0), Some(1)], 200.0)]));
}

#[test]
fn an_end_beside_the_track_is_none_of_the_piece() {
    let line = straight([0.0, 0.0], [20.0, 0.0]);
    let ends = vec![
        end(0.0, 0.0, 0.0, LEFT),
        end(20.0, 0.0, 0.0, RIGHT),
        end(10.0, 4.0, 0.0, LEFT + LEFT),
    ];
    let layout = read([vec![line], vec![], vec![]], ends, vec![]);
    assert_eq!(positions(&layout), one(&[([Some(0), Some(1)], 200.0)]));
    assert_eq!(layout.pieces[0].shape.ends().len(), 2);
}

#[test]
fn a_buffer_stop_has_one_end() {
    let line = straight([0.0, 0.0], [7.0, 0.0]);
    let ends = vec![end(0.0, 0.0, 0.0, RIGHT), end(0.0, 0.0, 0.0, LEFT)];
    let layout = read([vec![line], vec![], vec![]], ends, vec![]);
    assert_eq!(positions(&layout), one(&[([Some(0), None], 70.0)]));
}

#[test]
fn an_insulating_gap_is_part_of_the_way() {
    let gap = [(Name::Start, 10.0), (Name::End, 10.5)];
    let gap = gap.map(|(name, x)| (name, crate::test_plan::point(x, 0.0).into()));
    let gap = TestObject::new(&track::GAP, gap);
    let lines = [
        straight([0.0, 0.0], [10.0, 0.0]),
        straight([10.5, 0.0], [20.0, 0.0]),
    ];
    let ends = [
        end(0.0, 0.0, 0.0, LEFT),
        end(10.0, 0.0, 0.0, RIGHT),
        end(10.5, 0.0, 0.0, LEFT),
        end(20.0, 0.0, 0.0, RIGHT),
    ];
    let [start, before, after, finish] = &ends;
    let steps = vec![
        step([start, before], &lines[0], 10.0),
        step([before, after], &gap, 0.5),
        step([after, finish], &lines[1], 9.5),
    ];
    let file = file([lines.to_vec(), vec![], vec![gap]], ends.to_vec(), steps);
    check_fuzz_seed("anyrail", "gap.any", &file).unwrap();
    let layout = AnyrailLayoutImporter.read(&file).unwrap();
    assert_eq!(positions(&layout), one(&[([Some(0), Some(1)], 200.0)]));
    assert_eq!(layout.left_out.get(&LeftOut::Controls), Some(&1));
}

#[test]
fn a_turntable_has_a_position_for_every_place_of_its_bridge() {
    const EXITS: u32 = 8;
    let bridge = straight([-10.0, 0.0], [10.0, 0.0]);
    let ends = (0..EXITS).map(|number| {
        let direction = f64::from(number) / f64::from(EXITS) * TAU;
        let [x, y] = [-15.0 * direction.sin(), -15.0 * direction.cos()];
        end(x, y, 0.0, direction)
    });
    let layout = read([vec![bridge], vec![], vec![]], ends.collect(), vec![]);
    let found = positions(&layout);
    let expected: Vec<_> = (0..4)
        .map(|exit| {
            let way = ([Some(exit), Some(exit + 4)], 300.0);
            ((exit + 1).to_string(), vec![way])
        })
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn a_piece_whose_lines_lead_nowhere_keeps_its_ends() {
    let line = straight([0.0, 0.0], [20.0, 0.0]);
    let ends = vec![end(50.0, 0.0, 0.0, LEFT), end(70.0, 0.0, 0.0, RIGHT)];
    let layout = read([vec![line], vec![], vec![]], ends, vec![]);
    let kinds: Vec<_> = layout.problems.iter().map(|one| &one.kind).collect();
    assert_eq!(kinds, [&LayoutProblemKind::BrokenWays]);
    let ImportedShape::Ends(ends) = &layout.pieces[0].shape else {
        panic!("{layout:?}");
    };
    assert_eq!(ends[1].position, DVec2::new(700.0, 0.0));
}
