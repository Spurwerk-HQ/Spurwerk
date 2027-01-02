// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use glam::DVec2;
use proptest::prelude::*;
use spwk_geometry::api::Bounds;

use super::*;
use crate::connecting::Tolerance;
use crate::test_track::after;
use crate::test_track::id;
use crate::test_track::line_of;
use crate::test_track::mm;
use crate::test_track::oval;
use crate::test_track::stock_of;
use crate::test_track::with_run;

fn changed(plan: &TrackPlan, lengthening: &Lengthening) -> TrackPlan {
    let next = plan.last_id().next().unwrap();
    let edit = plan.refit(&lengthening.refit, next, Tolerance::default());
    after(plan, &edit.unwrap())
}

#[test]
fn one_side_moves_and_everything_stays_joined() {
    let lengths = [230.0, 107.0, 230.0, 107.0, 30.0];
    let plan = with_run(&TrackPlan::default(), DVec2::ZERO, &lengths);
    let stock = stock_of(&[230.0, 107.0, 30.0]);
    let width = |plan: &TrackPlan| {
        let curves = plan.pieces().flat_map(|piece| piece.curves());
        let bounds = curves.map(|curve| curve.bounds()).reduce(Bounds::union);
        let bounds = bounds.unwrap();
        bounds.greatest().x - bounds.least().x
    };
    proptest!(ProptestConfig::with_cases(48), |(wish in 1.0..900.0, place in 0_usize..5)| {
        let run = [id(place as u64 + 1)].into();
        let found = plan.lengthenings(&run, &stock, mm(wish)).unwrap();
        prop_assert!(!found.is_empty());
        for lengthening in found {
            let changed = changed(&plan, &lengthening);
            prop_assert_eq!(changed.open_endpoints().count(), 2);
            let expected = width(&plan) - lengths[place] + lengthening.length.millimetres();
            prop_assert!((width(&changed) - expected).abs() < 1e-6);
        }
    });
}
#[test]
fn only_other_lengths_of_the_stock_are_offered() {
    let plan = with_run(&TrackPlan::default(), DVec2::ZERO, &[230.0, 107.0]);
    let run = [id(1), id(2)].into();
    assert_eq!(plan.straight_length(&run), Some(mm(337.0)));
    let found = plan
        .lengthenings(&run, &stock_of(&[230.0, 107.0]), mm(337.0))
        .unwrap();
    let lengths: Vec<_> = found
        .iter()
        .map(|found| found.length.millimetres())
        .collect();
    assert_eq!(
        lengths,
        [
            107.0, 214.0, 230.0, 321.0, 428.0, 444.0, 460.0, 535.0, 551.0
        ]
    );
    let nothing = plan.lengthenings(&run, &stock_of(&[]), mm(337.0)).unwrap();
    assert_eq!(nothing, []);
}

#[test]
fn free_track_takes_the_length_as_it_is_wished() {
    let plan = line_of(3);
    let found = plan
        .lengthenings(&[id(2)].into(), &stock_of(&[]), mm(41.5))
        .unwrap();
    assert_eq!(found.len(), 1);
    let changed = changed(&plan, &found[0]);
    assert_eq!(changed.open_endpoints().count(), 2);
}

#[test]
fn loops_curves_and_locked_neighbours_are_refused() {
    let stock = stock_of(&[230.0]);
    let refused = |plan: &TrackPlan, piece| {
        let found = plan.lengthenings(&[piece].into(), &stock, mm(460.0));
        found.unwrap_err()
    };
    let plan = oval(&[230.0, 230.0]);
    assert_eq!(refused(&plan, id(1)), Refusal::ClosedLoop);
    assert_eq!(refused(&plan, id(3)), Refusal::NotStraight);

    let line = with_run(&TrackPlan::default(), DVec2::ZERO, &[230.0, 230.0, 230.0]);
    let one = line.set_locked(&[id(1)].into(), true).unwrap();
    let one = after(&line, &one);
    assert!(one.lengthenings(&[id(2)].into(), &stock, mm(460.0)).is_ok());
    let both = one.set_locked(&[id(3)].into(), true).unwrap();
    assert_eq!(refused(&after(&one, &both), id(2)), Refusal::Locked);
}
