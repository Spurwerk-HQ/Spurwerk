// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Track of an imported layout that has no article.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingShape;
use spwk_track::api::Group;
use spwk_track::api::ImportedAs;
use spwk_track::api::Marker;
use spwk_track::api::NewDrawing;
use spwk_track::api::Piece;
use spwk_track::api::Purpose;
use spwk_track::api::Source;
use spwk_track::api::TrackBed;
use spwk_track::api::TrackPlan;

use super::*;

/// A free turnout from a file of another program.
fn turnout() -> Window {
    let mm = Length::from_millimetres;
    let straight = Curve::straight(Pose::default(), mm(160.0)).unwrap();
    let branch = Curve::arc(
        Pose::default(),
        mm(600.0),
        Side::Left,
        Angle::from_degrees(15.0),
    );
    let branch = branch.unwrap();
    let ends = vec![Pose::default().reversed(), straight.end(), branch.end()];
    let ways = [("Normal", straight), ("Reverse", branch)];
    let ways = ways.map(|(name, curve)| (name.to_owned(), vec![vec![curve]]));
    let layers = TrackPlan::default().layers().to_vec();
    let piece = Piece {
        id: ObjectId::new(2).unwrap(),
        source: Source::Free,
        geometry: Some(Arc::new(TrackGeometry::new(ends, ways).unwrap())),
        placement: Placement::IDENTITY,
        layer: layers[0].id,
        is_locked: false,
        heights: BTreeMap::new(),
        bed: TrackBed::default(),
        imported_as: Some(Arc::new(ImportedAs {
            tool: "Example planner".to_owned(),
            brand: "Example".to_owned(),
            number: "4711".to_owned(),
            name: String::new(),
        })),
    };
    let track = TrackPlan::from_parts(layers, [piece], []).unwrap();
    opened(Project::from_parts(ProjectSettings::default(), Vec::new(), track).unwrap())
}

fn opened(project: Project) -> Window {
    let state = ProjectState {
        project: Arc::new(project.clone()),
        ..ProjectState::default()
    };
    let start = Start {
        project: state,
        ..Start::default()
    };
    let window = start.open();
    let editor = Editor::new(project);
    window.files.change(|content| content.editor = Some(editor));
    window
}

#[test]
fn the_inspector_says_where_a_piece_without_an_article_comes_from() {
    let mut window = turnout();
    window.press(Modifiers::COMMAND, Key::A);
    let _named = window
        .harness
        .get_by_role_and_label(Role::GridCell, "Turnout 2");
    let _heading = window
        .harness
        .get_by_role_and_label(Role::Group, "Imported from");
    let value = |label| window.value(Role::TextInput, label);
    assert_eq!(value("Format").as_deref(), Some("Example planner"));
    assert_eq!(value("Brand").as_deref(), Some("Example"));
    assert_eq!(value("Number").as_deref(), Some("4711"));
    let name = window
        .harness
        .query_by_role_and_label(Role::TextInput, "Name");
    assert!(name.is_none());
}

#[test]
fn a_marker_shows_what_it_stands_for_and_can_be_deleted() {
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let shape = DrawingShape::Marker(Marker {
        at: DVec2::new(100.0, 50.0),
        imported_as: Arc::new(ImportedAs {
            tool: "Example planner".to_owned(),
            brand: String::new(),
            number: String::new(),
            name: "943".to_owned(),
        }),
    });
    let mark = Command::Annotate { shape, layer };
    editor.execute(mark).unwrap();
    let mut window = opened(editor.project().clone());
    window.press(Modifiers::COMMAND, Key::A);
    let _named = window
        .harness
        .get_by_role_and_label(Role::GridCell, "Marker 2: Example planner 943");
    let value = |label| window.value(Role::TextInput, label);
    assert_eq!(value("Format").as_deref(), Some("Example planner"));
    assert_eq!(value("Name").as_deref(), Some("943"));
    window.go_to_item("Edit", "Delete");
    window.press(Modifiers::NONE, Key::Enter);
    let project = Arc::clone(&window.harness.state_mut().project.state().project);
    assert_eq!(project.track().drawings().count(), 0);
}

#[test]
fn a_building_says_where_it_comes_from_and_becomes_its_figures() {
    let line = |y: f64| DrawingShape::Line([DVec2::new(0.0, y), DVec2::new(100.0, y)]);
    let group = Group {
        figures: vec![line(0.0).into(), line(50.0).into()],
        imported_as: Some(Arc::new(ImportedAs {
            tool: "Example planner".to_owned(),
            brand: "Example".to_owned(),
            number: "S-1".to_owned(),
            name: "Shed".to_owned(),
        })),
    };
    let plan = TrackPlan::default();
    let layers = plan.layers().to_vec();
    let building = NewDrawing {
        purpose: Purpose::Building,
        ..DrawingShape::Group(group).into()
    };
    let building = DrawingObject::new(ObjectId::new(2).unwrap(), layers[0].id, building);
    let track = TrackPlan::from_parts(layers, [], []).unwrap();
    let track = track.with_drawings(vec![building]).unwrap();
    let project = Project::from_parts(ProjectSettings::default(), Vec::new(), track);
    let mut window = opened(project.unwrap());
    window.press(Modifiers::COMMAND, Key::A);
    let _named = window
        .harness
        .get_by_role_and_label(Role::GridCell, "Building 2: Example S-1 Shed");
    let brand = window.value(Role::TextInput, "Brand");
    assert_eq!(brand.as_deref(), Some("Example"));
    window.go_to_item("Drawing", "Ungroup");
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.shapes(), [line(0.0), line(50.0)]);
}

#[test]
fn a_turnout_without_an_article_is_edited_like_other_track_but_keeps_its_shape() {
    let mut window = turnout();
    window.press(Modifiers::COMMAND, Key::A);
    assert!(!window.can_run_track("Change shape…"));
    assert!(!window.can_run_track("Cut in the middle"));

    window.run_track("Add straight");
    assert_eq!(window.count(), [2, 1, 1]);
    window.press(Modifiers::COMMAND, Key::A);
    window.press(Modifiers::COMMAND, Key::C);
    window.press(Modifiers::COMMAND, Key::V);
    assert_eq!(window.count(), [4, 2, 2]);
    let copied = Arc::clone(&window.harness.state_mut().project.state().project);
    let origins = copied
        .track()
        .pieces()
        .filter(|piece| piece.imported_as.is_some());
    assert_eq!(origins.count(), 2);
}
