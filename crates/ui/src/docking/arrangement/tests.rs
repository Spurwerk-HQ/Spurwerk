// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::ops::Range;

use proptest::prelude::*;

use super::*;
use crate::docking::area::Group;

const PLAN: [Panel; 3] = [Panel::TrackPlan, Panel::Objects, Panel::Inspector];
const PLACE: WindowPlace = WindowPlace {
    position: Some([2000.0, 40.0]),
    size: [400.0, 300.0],
    scale: 1.0,
};
const FIRST: DockWindow = DockWindow::Floating(WindowKey(0));

fn group(panels: &[Panel], active: usize) -> Area {
    Area::group(panels.to_vec(), active).unwrap()
}

/// The plan beside two tools.
fn three_panels() -> Arrangement {
    Arrangement::initial(Workspace::Plan).complete(&PLAN)
}

/// The panels of each group in the main window.
fn main_groups(arrangement: &Arrangement) -> Vec<Vec<Panel>> {
    let groups = arrangement.main.iter().flat_map(Area::groups);
    groups.map(|group| group.panels().to_vec()).collect()
}

#[test]
fn a_workspace_starts_with_its_view_beside_its_tools() {
    for workspace in Workspace::ALL {
        let arrangement = Arrangement::initial(workspace);
        let panels = arrangement.main.as_ref().map(Area::panels);
        assert_eq!(panels.as_deref(), Some(Panel::of(workspace)));
        assert_eq!(arrangement.floating, []);
        let Some(Area::Split(split)) = &arrangement.main else {
            panic!("{workspace:?} is not split");
        };
        assert_eq!(split.direction(), Direction::Row);
    }
}

#[test]
fn a_panel_that_a_new_version_brings_joins_its_companion() {
    let plan = Panel::of(Workspace::Plan);
    let shared = vec![Panel::Objects, Panel::Findings, Panel::Layers];
    let initial = Arrangement::initial(Workspace::Plan);
    let expected = [
        vec![Panel::TrackPlan],
        shared.clone(),
        vec![Panel::Inspector, Panel::Catalogue],
    ];
    assert_eq!(main_groups(&initial), expected);
    assert_eq!(main_groups(&three_panels().complete(plan)), expected);
    let mut floating = three_panels();
    floating.float(Panel::Objects, PLACE);
    let floating = floating.complete(plan);
    assert_eq!(floating.area(FIRST).map(Area::panels), Some(shared));
}

#[test]
fn a_floating_panel_comes_back_when_its_window_closes() {
    let mut arrangement = three_panels();
    arrangement.float(Panel::Inspector, PLACE);
    assert_eq!(arrangement.window_of(Panel::Inspector), Some(FIRST));
    assert_eq!(
        main_groups(&arrangement),
        [[Panel::TrackPlan], [Panel::Objects]]
    );
    arrangement.dock_back(WindowKey(0));
    assert_eq!(arrangement.floating, []);
    assert_eq!(
        main_groups(&arrangement),
        [
            vec![Panel::TrackPlan, Panel::Inspector],
            vec![Panel::Objects]
        ]
    );
    let main = arrangement.main.unwrap();
    let front = main.group_of(Panel::Inspector).and_then(Group::active);
    assert_eq!(front, Some(Panel::Inspector));
}

#[test]
fn a_floating_window_closes_with_its_last_panel() {
    let mut arrangement = three_panels();
    arrangement.float(Panel::Inspector, PLACE);
    arrangement.move_to(Panel::Objects, Destination::Window(FIRST));
    let floating = arrangement.area(FIRST).map(Area::panels);
    assert_eq!(floating, Some(vec![Panel::Inspector, Panel::Objects]));
    arrangement.move_to(Panel::Inspector, Destination::Window(DockWindow::Main));
    arrangement.move_to(Panel::Objects, Destination::Window(DockWindow::Main));
    assert_eq!(arrangement.floating, []);
}

#[test]
fn every_panel_can_float() {
    let mut arrangement = three_panels();
    for panel in PLAN {
        arrangement.float(panel, PLACE);
    }
    assert_eq!(arrangement.main, None);
    assert_eq!(arrangement.floating.len(), PLAN.len());
    arrangement.move_to(Panel::Objects, Destination::Window(DockWindow::Main));
    assert_eq!(main_groups(&arrangement), [[Panel::Objects]]);
}

#[test]
fn a_panel_goes_to_each_side_of_another() {
    let [plan, objects, inspector] = PLAN;
    for (side, expected) in [
        (Side::Same, vec![vec![plan, inspector], vec![objects]]),
        (Side::Left, vec![vec![inspector], vec![plan], vec![objects]]),
        (
            Side::Right,
            vec![vec![plan], vec![inspector], vec![objects]],
        ),
        (
            Side::Above,
            vec![vec![inspector], vec![plan], vec![objects]],
        ),
        (
            Side::Below,
            vec![vec![plan], vec![inspector], vec![objects]],
        ),
    ] {
        let mut arrangement = three_panels();
        arrangement.move_to(inspector, Destination::Beside(plan, side));
        assert_eq!(main_groups(&arrangement), expected, "{side:?}");
    }
}

#[test]
fn a_new_part_beside_a_panel_takes_half_of_its_space() {
    let mut arrangement = three_panels();
    let destination = Destination::Beside(Panel::TrackPlan, Side::Right);
    arrangement.move_to(Panel::Inspector, destination);
    let Some(Area::Split(split)) = &arrangement.main else {
        panic!("the main window is not split");
    };
    let shares: Vec<_> = split.parts().iter().map(|part| part.share).collect();
    assert_eq!(shares, [1.5, 1.5, 1.0]);
}

#[test]
fn a_destination_that_is_not_there_changes_nothing() {
    let before = three_panels();
    for destination in [
        Destination::Window(FIRST),
        Destination::Beside(Panel::Throttles, Side::Left),
        Destination::Beside(Panel::Objects, Side::Left),
    ] {
        let mut arrangement = before.clone();
        arrangement.move_to(Panel::Objects, destination);
        assert_eq!(arrangement, before, "{destination:?}");
    }
}

#[test]
fn the_tab_in_front_stays_when_one_before_it_goes() {
    let mut arrangement = Arrangement {
        main: Some(group(&PLAN, 2)),
        floating: Vec::new(),
    };
    arrangement.float(Panel::TrackPlan, PLACE);
    let main = arrangement.main.unwrap();
    assert_eq!(main, group(&[Panel::Objects, Panel::Inspector], 1));
}

#[test]
fn extreme_shares_of_nested_parts_stay_above_zero() {
    let parts = |shares: [f32; 2], panels: [Panel; 2]| {
        let parts = shares.into_iter().zip(panels);
        let parts = parts.map(|(share, panel)| Part {
            share,
            area: group(&[panel], 0),
        });
        Area::split(Direction::Row, parts.collect()).unwrap()
    };
    let inner = parts(
        [f32::MIN_POSITIVE, f32::MAX],
        [Panel::Inspector, Panel::Objects],
    );
    let outer = [
        (f32::MIN_POSITIVE, inner),
        (f32::MAX, group(&[Panel::TrackPlan], 0)),
    ];
    let outer = outer.map(|(share, area)| Part { share, area });
    let area = Area::split(Direction::Row, outer.into()).unwrap();
    assert!(is_tidy(&area), "{area:?}");
}

#[test]
fn wrong_shares_become_usual_ones() {
    for share in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let parts = [Panel::TrackPlan, Panel::Objects].map(|panel| Part {
            share,
            area: group(&[panel], 0),
        });
        let Some(Area::Split(split)) = Area::split(Direction::Row, parts.into()) else {
            panic!("two parts are a split");
        };
        assert!(split.parts().iter().all(|part| part.share > 0.0));
    }
}

#[test]
fn the_sizes_of_parts_are_finite_for_every_share() {
    let shares = [f32::MAX, f32::MAX, f32::MAX, f32::MIN_POSITIVE, 1e38, 1.0];
    let panels = [
        Panel::TrackPlan,
        Panel::Objects,
        Panel::Inspector,
        Panel::Parts,
        Panel::Documents,
        Panel::Decoders,
    ];
    let part = |share, area| Part { share, area };
    let parts = |range: Range<usize>| {
        let parts = shares[range.clone()].iter().zip(&panels[range]);
        parts.map(|(share, panel)| part(*share, group(&[*panel], 0)))
    };
    let inner = Area::split(Direction::Row, parts(0..3).collect()).unwrap();
    let nested = parts(3..6).chain([part(f32::MAX, inner)]).collect();
    let Some(Area::Split(split)) = Area::split(Direction::Row, nested) else {
        panic!("several parts are a split");
    };
    assert_eq!(split.parts().len(), 6);
    let whole: f32 = split.parts().iter().map(|part| part.share).sum();
    assert!(whole.is_finite());
    for part in split.parts() {
        let size = 1000.0 * part.share / whole;
        assert!(size > 0.0 && size < 1000.0, "{part:?}");
    }
}

#[test]
fn a_nested_share_that_is_too_small_to_scale_becomes_a_usual_one() {
    let part = |share, area| Part { share, area };
    let inner = [
        part(f32::MIN_POSITIVE, group(&[Panel::TrackPlan], 0)),
        part(f32::MAX, group(&[Panel::Objects], 0)),
    ];
    let inner = Area::split(Direction::Row, inner.into()).unwrap();
    let outer = [part(1.0, inner), part(1.0, group(&[Panel::Inspector], 0))];
    let Some(Area::Split(split)) = Area::split(Direction::Row, outer.into()) else {
        panic!("three parts are a split");
    };
    assert_eq!(split.parts().len(), 3);
    assert!(split.parts().iter().all(|part| part.share > 0.0));
}

#[derive(Clone, Copy, Debug)]
enum Step {
    Float(usize),
    Move(usize, usize, Side),
    MoveToMain(usize),
    Close(usize),
}

fn step() -> impl Strategy<Value = Step> {
    let side = prop_oneof![
        Just(Side::Same),
        Just(Side::Left),
        Just(Side::Right),
        Just(Side::Above),
        Just(Side::Below),
    ];
    prop_oneof![
        (0..3_usize).prop_map(Step::Float),
        (0..3_usize, 0..3_usize, side).prop_map(|(one, two, side)| Step::Move(one, two, side)),
        (0..3_usize).prop_map(Step::MoveToMain),
        (0..3_usize).prop_map(Step::Close),
    ]
}

/// Any tree of panels, repeated and foreign ones among them.
fn area() -> impl Strategy<Value = Option<Area>> {
    let panel = prop_oneof![
        Just(Panel::TrackPlan),
        Just(Panel::Objects),
        Just(Panel::Inspector),
        Just(Panel::Throttles),
    ];
    let group = (prop::collection::vec(panel, 0..4), 0..5_usize)
        .prop_map(|(panels, active)| Area::group(panels, active));
    group.prop_recursive(4, 16, 3, |inner| {
        let part =
            (any::<f32>(), inner).prop_map(|(share, area)| Some(Part { share, area: area? }));
        let direction = prop_oneof![Just(Direction::Row), Just(Direction::Column)];
        (direction, prop::collection::vec(part, 0..4)).prop_map(|(direction, parts)| {
            Area::split(direction, parts.into_iter().flatten().collect())
        })
    })
}

/// No split has fewer than two parts or holds one in its own direction.
fn is_tidy(area: &Area) -> bool {
    let Area::Split(split) = area else {
        return true;
    };
    split.parts().len() >= 2
        && split.parts().iter().all(|part| {
            let nested = matches!(
                &part.area,
                Area::Split(inner) if inner.direction() == split.direction()
            );
            !nested && part.share.is_finite() && part.share > 0.0 && is_tidy(&part.area)
        })
}

fn check(arrangement: &Arrangement) {
    let areas = || {
        arrangement
            .windows()
            .filter_map(|window| arrangement.area(window))
    };
    let mut panels: Vec<_> = areas().flat_map(Area::panels).collect();
    panels.sort_unstable();
    assert_eq!(panels, PLAN);
    assert!(areas().all(is_tidy), "{arrangement:?}");
    let keys: BTreeSet<_> = arrangement.windows().collect();
    assert_eq!(keys.len(), arrangement.windows().count());
}

proptest! {
    #[test]
    fn no_step_loses_or_repeats_a_panel(steps in prop::collection::vec(step(), 0..24)) {
        let mut arrangement = three_panels();
        for step in steps {
            match step {
                Step::Float(one) => arrangement.float(PLAN[one], PLACE),
                Step::Move(one, two, side) => {
                    arrangement.move_to(PLAN[one], Destination::Beside(PLAN[two], side));
                }
                Step::MoveToMain(one) => {
                    arrangement.move_to(PLAN[one], Destination::Window(DockWindow::Main));
                }
                Step::Close(index) => {
                    if let Some(window) = arrangement.floating.get(index) {
                        arrangement.dock_back(window.key);
                    }
                }
            }
            check(&arrangement);
        }
    }

    #[test]
    fn any_arrangement_is_completed(main in area(), others in prop::collection::vec(area(), 0..3)) {
        let floating = (0..).map(WindowKey).zip(others).filter_map(|(key, area)| {
            Some(FloatingWindow { key, area: area?, place: PLACE, full_screen: None })
        });
        let arrangement = Arrangement { main, floating: floating.collect() };
        check(&arrangement.complete(&PLAN));
    }
}
