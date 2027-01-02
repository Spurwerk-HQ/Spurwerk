// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use proptest::prelude::*;
use spwk_shared_kernel::api::Angle;

use super::*;
use crate::connecting::Tolerance;
use crate::test_track::after;
use crate::test_track::fork;
use crate::test_track::id;
use crate::test_track::line_of;
use crate::test_track::mm;
use crate::test_track::oval;
use crate::test_track::stock_of;
use crate::test_track::turnout_article;
use crate::test_track::with_run;

const GAP: Length = Length::from_millimetres(0.5);

/// The turnout held so that it would begin at `x` on the x axis.
fn held(x: f64) -> Placement {
    Placement::new(DVec2::new(x, 4.0), Angle::from_degrees(5.0))
}

fn fitted(plan: &TrackPlan, refit: &Refit) -> TrackPlan {
    let next = plan.last_id().next().unwrap();
    after(
        plan,
        &plan.refit(refit, next, Tolerance::default()).unwrap(),
    )
}

/// The lengths of the pieces that are laid beside the turnout.
fn laid(refit: &Refit) -> Vec<f64> {
    let lengths = refit.placed.iter().map(|piece| piece.geometry.length());
    let lengths = lengths.map(|length| length.millimetres().round());
    lengths
        .filter(|length| (*length - 200.0).abs() > 0.5)
        .collect()
}

#[test]
fn a_turnout_takes_the_place_of_as_few_straights_as_possible() {
    let plan = with_run(&TrackPlan::default(), DVec2::ZERO, &[230.0, 230.0, 230.0]);
    let stock = stock_of(&[230.0, 30.0]);
    let article = turnout_article();
    let refit = plan
        .fit_in(&article, held(250.0), id(2), &stock, GAP)
        .unwrap();
    assert_eq!(refit.removed, [id(2)].into());
    assert_eq!(laid(&refit), [30.0]);
    assert_eq!(refit.remaining(), Length::ZERO);
    let plan = fitted(&plan, &refit);
    // The beginning, the end and the branch are open.
    assert_eq!(plan.open_endpoints().count(), 3);

    // No 30 mm straight: two pieces make way for 200 + 100 + 160 mm.
    let stock = stock_of(&[100.0, 160.0]);
    let whole = with_run(&TrackPlan::default(), DVec2::ZERO, &[230.0, 230.0, 230.0]);
    let refit = whole
        .fit_in(&article, held(250.0), id(2), &stock, GAP)
        .unwrap();
    assert_eq!(refit.removed.len(), 2);
    assert_eq!(laid(&refit).iter().sum::<f64>(), 260.0);
}

#[test]
fn what_no_straight_fills_remains_as_a_gap() {
    let plan = with_run(&TrackPlan::default(), DVec2::ZERO, &[230.0]);
    let stock = stock_of(&[27.0]);
    let refit = plan
        .fit_in(&turnout_article(), held(0.0), id(1), &stock, GAP)
        .unwrap();
    assert!((refit.remaining() - mm(3.0)).abs() < mm(1e-6));
    assert_eq!(laid(&refit), [27.0]);
}

#[test]
fn free_track_is_cut_where_the_turnout_is_held() {
    let plan = line_of(3);
    let refit = plan
        .fit_in(&turnout_article(), held(41.0), id(2), &stock_of(&[]), GAP)
        .unwrap();
    let laid = laid(&refit);
    assert_eq!(laid.iter().sum::<f64>(), 100.0, "{laid:?}");
    let plan = fitted(&plan, &refit);
    assert_eq!(plan.open_endpoints().count(), 3);
}

#[test]
fn only_a_straight_line_that_is_long_enough_takes_a_turnout() {
    let stock = stock_of(&[30.0]);
    let article = turnout_article();
    let short = with_run(&TrackPlan::default(), DVec2::ZERO, &[150.0]);
    let refused = short.fit_in(&article, held(0.0), id(1), &stock, GAP);
    assert_eq!(refused.unwrap_err(), Refusal::NoRoom);
    let refused = fork().fit_in(&article, held(0.0), id(2), &stock, GAP);
    assert_eq!(refused.unwrap_err(), Refusal::NotStraight);
}

#[test]
fn a_held_turnout_turns_onto_the_line_beside_it() {
    let plan = line_of(3);
    let near = plan.straight_near(DVec2::new(150.0, 6.0), mm(10.0));
    assert_eq!(near, Some(id(2)));
    assert_eq!(plan.straight_near(DVec2::new(150.0, 60.0), mm(10.0)), None);
    let geometry = turnout_article().track.geometry.clone();
    let backwards = Placement::new(DVec2::new(250.0, 3.0), Angle::from_degrees(170.0));
    let placement = plan.on_line(&geometry, backwards, id(2)).unwrap();
    assert!((placement.rotation().normalised().abs().degrees() - 180.0).abs() < 1e-9);
    assert!(placement.offset().y.abs() < 1e-9);
}

#[test]
fn a_loop_stays_closed() {
    let plan = oval(&[230.0, 107.0, 230.0, 107.0, 230.0]);
    let stock = stock_of(&[230.0, 107.0, 37.0, 30.0]);
    proptest!(ProptestConfig::with_cases(64), |(x in 0.0..700.0, is_backwards in any::<bool>())| {
        let held = if is_backwards {
            Placement::new(DVec2::new(x + 200.0, 0.0), Angle::from_degrees(180.0))
        } else {
            held(x)
        };
        let line = plan.straight_near(DVec2::new(x + 100.0, 0.0), mm(1.0)).unwrap();
        let refit = plan.fit_in(&turnout_article(), held, line, &stock, GAP).unwrap();
        prop_assert_eq!(refit.remaining(), Length::ZERO);
        let changed = fitted(&plan, &refit);
        // Only the branch is open.
        prop_assert_eq!(changed.open_endpoints().count(), 1);
    });
}
