// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests of what is drawn after an edit and found on the plan.

use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_shared_kernel::api::Angle;
use spwk_theme::api::ColourToken;
use spwk_theme::api::Theme;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Platform;

use super::*;
use crate::test_plan::editor_with;
use crate::test_plan::piece_id;
use crate::test_plan::straight;
use crate::test_plan::three_layers;

fn show(plan: &mut DrawnPlan, editor: &Editor) {
    let project = Arc::new(editor.project().clone());
    show_in(plan, &project, spwk_theme::api::dark().unwrap());
}

fn show_in(plan: &mut DrawnPlan, project: &Arc<Project>, theme: Theme) {
    let kit = Kit::new(theme, Platform::Windows);
    plan.update(project, Look::of(project, &kit));
}

fn meshes(plan: &DrawnPlan) -> Vec<*const TileMesh> {
    let everything = plan.bounds().unwrap();
    plan.tiles_in(everything)
        .map(|(_, mesh)| Arc::as_ptr(mesh))
        .collect()
}

#[test]
fn an_edit_draws_only_its_tile_again() {
    let mut editor = editor_with(vec![straight(0.0, 0.0), straight(5000.0, 0.0)]);
    let mut plan = DrawnPlan::default();
    show(&mut plan, &editor);
    let before = meshes(&plan);
    let first = BTreeSet::from([piece_id(editor.project(), 0)]);
    editor.execute(Command::Remove(first)).unwrap();
    show(&mut plan, &editor);
    let [_, far] = before.as_slice() else {
        panic!("{before:?}");
    };
    assert_eq!(meshes(&plan), [*far]);
    editor.undo();
    show(&mut plan, &editor);
    assert_eq!(meshes(&plan).len(), 2);
}

#[test]
fn another_theme_changes_the_track_of_the_same_plan_at_once() {
    let editor = editor_with(vec![straight(0.0, 0.0)]);
    let project = Arc::new(editor.project().clone());
    let id = piece_id(&project, 0);
    let mut plan = DrawnPlan::default();
    let dark = spwk_theme::api::default_theme().unwrap();
    show_in(&mut plan, &project, dark.theme().clone());
    let mut ink = dark.theme().colour(ColourToken::TextPrimary);
    for theme in spwk_theme::api::bundled_themes(&dark).unwrap() {
        let before = Arc::clone(&plan.piece(id).unwrap().mesh);
        show_in(&mut plan, &project, theme.theme().clone());
        let after = &plan.piece(id).unwrap().mesh.centre_lines;
        let mut fresh = DrawnPlan::default();
        show_in(&mut fresh, &project, theme.theme().clone());
        let expected = &fresh.piece(id).unwrap().mesh.centre_lines;
        assert_eq!(after, expected, "{}", theme.id());
        let next = theme.theme().colour(ColourToken::TextPrimary);
        assert_eq!(after != &before.centre_lines, ink != next, "{}", theme.id());
        ink = next;
    }
}

#[test]
fn a_piece_becomes_triangles_only_when_it_changes() {
    let mut editor = editor_with(vec![straight(0.0, 0.0), straight(0.0, 50.0)]);
    let mut plan = DrawnPlan::default();
    show(&mut plan, &editor);
    let [moved, still] = [0, 1].map(|place| piece_id(editor.project(), place));
    let mesh = |plan: &DrawnPlan, id| Arc::downgrade(&plan.piece(id).unwrap().mesh);
    let before = [moved, still].map(|id| mesh(&plan, id));
    let movement = Placement::new(DVec2::new(0.0, -20.0), Angle::ZERO);
    let pieces = BTreeSet::from([moved]);
    editor.execute(Command::Move { pieces, movement }).unwrap();
    show(&mut plan, &editor);
    assert!(!mesh(&plan, moved).ptr_eq(&before[0]));
    assert!(mesh(&plan, still).ptr_eq(&before[1]), "in the same tile");
}

#[test]
fn a_plan_has_so_many_points() {
    let straight = |y: f64| Curve::between(DVec2::new(0.0, y), DVec2::new(1e5, y)).unwrap();
    let mut editor = editor_with((0..3).map(|row| straight(f64::from(row) * 50.0)).collect());
    let mut plan = DrawnPlan {
        left: RoomLeft {
            fine: PointsLeft::of(10_000),
            ..RoomLeft::for_track()
        },
        ..DrawnPlan::default()
    };
    let kit = Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows);
    let project = Arc::new(editor.project().clone());
    plan.look = Look::of(&project, &kit);
    let sleepers = |plan: &DrawnPlan| {
        let pieces = plan.pieces.values();
        pieces
            .map(|placed| placed.mesh.sleeper_count > 0)
            .collect::<Vec<_>>()
    };
    plan.update(&project, plan.look.clone());
    assert_eq!(sleepers(&plan), [true, true, false]);

    let first = BTreeSet::from([piece_id(&project, 0), piece_id(&project, 2)]);
    editor.execute(Command::Remove(first)).unwrap();
    show(&mut plan, &editor);
    editor.undo();
    show(&mut plan, &editor);
    assert_eq!(sleepers(&plan), [true, true, false]);
}

#[test]
fn a_hit_test_on_a_large_layout_looks_at_the_pieces_nearby_only() {
    let places = (0..5_000).map(|place| (f64::from(place % 50), f64::from(place / 50)));
    let curves = places.map(|(column, row)| straight(column * 150.0, row * 40.0));
    let editor = editor_with(curves.collect());
    let mut plan = DrawnPlan::default();
    show(&mut plan, &editor);
    let point = DVec2::new(7.0 * 150.0 + 50.0, 9.0 * 40.0);
    let wanted = Some(piece_id(editor.project(), 9 * 50 + 7));
    assert_eq!(plan.piece_at(point, 5.0), wanted);
    let looked_at = plan.near(Bounds::at(point).grown(5.0)).count();
    assert_eq!(looked_at, 1);
}

#[test]
fn the_pointer_finds_the_nearest_piece() {
    let editor = editor_with(vec![straight(0.0, 0.0), straight(0.0, 50.0)]);
    let mut plan = DrawnPlan::default();
    show(&mut plan, &editor);
    let ids = [0, 1].map(|place| piece_id(editor.project(), place));
    for (y, expected) in [(20.0, Some(ids[0])), (30.0, Some(ids[1])), (80.0, None)] {
        assert_eq!(plan.piece_at(DVec2::new(50.0, y), 15.0), expected, "{y}");
    }
}

#[test]
fn hidden_and_locked_layers_take_no_input() {
    let editor = three_layers();
    let mut plan = DrawnPlan::default();
    show(&mut plan, &editor);
    let [open, hidden, locked] = [0, 1, 2].map(|place| piece_id(editor.project(), place));
    assert!(plan.piece(hidden).is_none());
    assert!(plan.piece(locked).is_some());
    assert_eq!(plan.piece_at(DVec2::new(50.0, 200.0), 15.0), None);
    let everything = plan.bounds().unwrap();
    assert_eq!(plan.objects_in(everything).collect::<Vec<_>>(), [open]);
    assert_eq!(plan.next(open, Direction::Up), None);
}
