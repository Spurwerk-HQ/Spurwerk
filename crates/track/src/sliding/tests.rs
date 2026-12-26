// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use glam::DVec2;
use proptest::prelude::*;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Angle;

use super::*;
use crate::closing::BridgeKind;
use crate::connecting::Tolerance;
use crate::connection::Insulation;
use crate::placing::NewPiece;
use crate::test_track::after;
use crate::test_track::fork;
use crate::test_track::id;
use crate::test_track::mm;
use crate::test_track::oval;
use crate::test_track::stock_of;
use crate::test_track::turnout_article;
use crate::test_track::with;

const GAP: Length = Length::from_millimetres(0.5);

/// A loop with a turnout at 230 mm, numbered 100, and a straight at its branch.
fn loop_with_turnout() -> (TrackPlan, Stock) {
    let plan = oval(&[230.0, 107.0, 230.0, 230.0]);
    let stock = stock_of(&[230.0, 107.0, 137.0, 30.0]);
    let held = Placement::new(DVec2::new(230.0, 0.0), Angle::ZERO);
    let refit = plan
        .fit_in(&turnout_article(), held, id(2), &stock, GAP)
        .unwrap();
    let edit = plan.refit(&refit, id(100), Tolerance::default()).unwrap();
    let plan = after(&plan, &edit);
    let (_, branch) = plan.open_endpoints().next().unwrap();
    let layer = plan.layers()[0].id;
    let siding = Curve::straight(branch, mm(300.0)).unwrap();
    (with(&plan, [NewPiece::free(siding, layer)]), stock)
}

fn turnout_of(plan: &TrackPlan) -> ObjectId {
    let mut pieces = plan.pieces();
    pieces
        .find(|piece| piece.endpoints().count() == 3)
        .unwrap()
        .id
}

fn slid(plan: &TrackPlan, slide: &Slide) -> TrackPlan {
    let next = plan.last_id().next().unwrap();
    let edit = plan.refit(&slide.refit, next, Tolerance::default());
    after(plan, &edit.unwrap())
}

#[test]
fn a_loop_stays_closed_and_the_branch_moves_along() {
    let (plan, stock) = loop_with_turnout();
    let turnout = turnout_of(&plan);
    let place = |plan: &TrackPlan| plan.piece(turnout).unwrap().placement.offset();
    proptest!(ProptestConfig::with_cases(48), |(wish in -400.0..400.0)| {
        let slides = plan.slides(turnout, &stock, mm(wish), GAP).unwrap();
        prop_assert!(!slides.is_empty());
        for slide in slides {
            let changed = slid(&plan, &slide);
            prop_assert_eq!(changed.open_endpoints().count(), 1);
            let way = (place(&changed) - place(&plan)).length();
            prop_assert!((way - slide.distance.abs().millimetres()).abs() < 1e-6);
        }
    });
}
#[test]
fn free_track_beside_a_turnout_takes_any_length() {
    let plan = fork();
    let stock = stock_of(&[]);
    let slides = plan.slides(id(2), &stock, mm(37.5), GAP).unwrap();
    let [slide] = slides.as_slice() else {
        panic!("{slides:?}");
    };
    assert_eq!(slide.distance.abs(), mm(37.5));
    let changed = slid(&plan, slide);
    assert_eq!(changed.connections().count(), 3);
    let far = plan.slides(id(2), &stock, mm(5_000.0), GAP).unwrap();
    assert_eq!(far[0].distance, mm(99.0));
}

#[test]
fn insulated_joints_stay_insulated() {
    let plan = fork();
    let (end, _) = plan
        .connections_of(id(2))
        .find(|(_, other)| other.piece == id(4))
        .unwrap();
    let plan = after(&plan, &plan.insulate(end, Insulation::Both).unwrap());
    let slides = plan.slides(id(2), &stock_of(&[]), mm(10.0), GAP).unwrap();
    assert_eq!(slid(&plan, &slides[0]).insulation(end), Insulation::Both);
}

#[test]
fn a_loop_that_would_open_and_a_missing_line_are_refused() {
    let plan = fork();
    let stock = stock_of(&[]);
    let refused = plan.slides(id(1), &stock, mm(10.0), GAP);
    assert_eq!(refused.unwrap_err(), Refusal::NotStraight);

    let lone = plan.remove(&[id(1), id(3)].into()).unwrap();
    let refused = after(&plan, &lone).slides(id(2), &stock, mm(10.0), GAP);
    assert_eq!(refused.unwrap_err(), Refusal::NoRoom);

    let ends: Vec<_> = plan.open_endpoints().map(|(end, _)| end).collect();
    let [start, .., siding] = ends.as_slice() else {
        panic!("{ends:?}");
    };
    let ends = [*siding, *start];
    let kind = BridgeKind::Bent;
    let edit = plan.bridge(ends, kind, id(5), None, Tolerance::default());
    let looped = after(&plan, &edit.unwrap());
    let refused = looped.slides(id(2), &stock, mm(10.0), GAP);
    assert_eq!(refused.unwrap_err(), Refusal::ClosedLoop);
}

#[test]
fn a_locked_siding_keeps_the_turnout_in_place() {
    let plan = fork();
    let plan = after(&plan, &plan.set_locked(&[id(4)].into(), true).unwrap());
    let refused = plan.slides(id(2), &stock_of(&[]), mm(10.0), GAP);
    assert_eq!(refused.unwrap_err(), Refusal::Locked);
}
