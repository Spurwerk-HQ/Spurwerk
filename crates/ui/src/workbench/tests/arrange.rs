// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Mirroring and lining up pieces, and the grid that draws them to it.

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Side;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_canvas::api::GridDots;
use spwk_ui_canvas::api::GridSnap;

use super::imports::set;
use super::*;

/// The data set of two articles that are a left and a right turnout.
fn turnouts(version: &str) -> ImportedSet {
    let known = set("Example turnouts", version);
    let articles = known.articles().zip([Side::Left, Side::Right]);
    let articles = articles.map(|(article, side)| {
        let mm = |value| Value::plain(Length::from_millimetres(value));
        let measures = Measures::Turnout {
            length: mm(200.0),
            lead: mm(20.0),
            radius: mm(600.0),
            angle: Value::plain(Angle::from_degrees(15.0)),
            side,
        };
        let mut article = Article::clone(article);
        article.track.geometry = measures.geometry().unwrap();
        article.track.measures = measures;
        article
    });
    ImportedSet::new(known.source().clone(), articles)
}

/// A Project with one left turnout, beside a Catalogue with the first `count` articles of the set.
pub(super) fn with_left_turnout(version: &str, count: usize) -> (Editor, Arc<Catalogue>) {
    let set = turnouts(version);
    let left = Arc::clone(set.articles().next().unwrap());
    let known = set.articles().take(count).map(|one| Article::clone(one));
    let known = ImportedSet::new(set.source().clone(), known);
    let mut editor = Editor::new(Project::default());
    let place = Edit::PlaceArticle {
        article: left,
        placement: Placement::IDENTITY,
        layer: ObjectId::FIRST,
    };
    editor.execute(place).unwrap();
    (editor, Arc::new(Catalogue::of(vec![Arc::new(known)])))
}

fn mirror(count: usize) -> Window {
    let (editor, catalogue) = with_left_turnout("a", count);
    let project = ProjectState {
        project: Arc::new(editor.project().clone()),
        catalogue,
        ..ProjectState::default()
    };
    let mut window = Start {
        project,
        ..Start::default()
    }
    .open();
    window.files.change(|content| content.editor = Some(editor));
    window.press(Modifiers::COMMAND, Key::A);
    window.go_to_item("Track", "Mirror left to right");
    window.press(Modifiers::NONE, Key::Enter);
    window
}

#[test]
fn a_mirrored_left_turnout_is_the_right_one_of_the_catalogue() {
    let mut window = mirror(2);
    assert!(!window.has_dialog());
    let workbench = window.harness.state_mut();
    let project = Arc::clone(&workbench.project.state().project);
    let piece = project.track().pieces().next().unwrap();
    let article = project.article(piece.source.article().unwrap()).unwrap();
    assert_eq!(article.number().unwrap().number, "S2");
    assert!(!piece.placement.is_mirrored());
}

#[test]
fn a_turnout_without_counterpart_stays_and_the_user_is_told() {
    let window = mirror(1);
    assert!(window.has_dialog());
    let text = "The Catalogue holds no mirrored counterpart of article S1. Nothing was changed.";
    assert_eq!(window.harness.query_all_by_label_contains(text).count(), 1);
    assert_eq!(window.files.requests().len(), 0);
}

#[test]
fn pieces_line_up_and_the_grid_is_switched_in_the_menu() {
    let mut window = track::editing();
    window.run_track("Add straight");
    window.press_on_plan(Key::Escape);
    window.run_track("Add straight");
    assert!(!window.is_item_enabled("Track", "Align in a row"));
    window.press(Modifiers::COMMAND, Key::A);
    window.go_to_item("Track", "Align in a column");
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.files.requests().len(), 2);
    window.go_to_item("Track", "Align directions");
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.files.requests().len(), 2);
    window.go_to_item("Track", "Align in a row");
    window.press(Modifiers::NONE, Key::Enter);
    let requests = window.files.requests();
    assert!(requests.last().unwrap().starts_with("Edit Arrange"));

    for expected in [GridSnap::On, GridSnap::Off] {
        window.go_to_item("View", "Snap to grid");
        window.press(Modifiers::NONE, Key::Enter);
        assert_eq!(window.harness.state_mut().views.grid_mut().snap, expected);
    }
    for expected in [GridDots::Hidden, GridDots::Shown] {
        window.go_to_item("View", "Show grid");
        window.press(Modifiers::NONE, Key::Enter);
        assert_eq!(window.harness.state_mut().views.grid_mut().dots, expected);
    }
}

#[test]
fn several_pieces_turn_together_by_a_typed_angle() {
    let mut window = track::editing();
    window.run_track("Add straight");
    window.run_track("Add straight");
    window.press(Modifiers::COMMAND, Key::A);
    window.enter_number("Turn by", "30");
    let requests = window.files.requests();
    assert!(requests.last().unwrap().starts_with("Edit Move"));
    let shown = window.value(Role::SpinButton, "Turn by");
    assert_eq!(
        shown.as_deref(),
        Some("0 °"),
        "the next turn starts from here"
    );
    let track = window.harness.state_mut().project.state().project.track();
    for piece in track.pieces() {
        let turned = piece.curves()[0].start().direction.degrees();
        assert!((turned - 30.0).abs() < 1e-6, "{turned}");
    }
    assert_eq!(track.connections().count(), 1);
}

#[test]
fn another_unit_changes_what_is_shown_and_no_stored_value() {
    let mut window = track::editing();
    window.run_track("Add straight");
    let before = Arc::clone(&window.harness.state_mut().project.state().project);
    let count = window.files.requests().len();
    for (unit, shown) in [
        (LengthUnit::Centimetres, "10 cm"),
        (LengthUnit::Inches, "3.937 in"),
        (LengthUnit::InchFractions, "3 15/16 in"),
        (LengthUnit::Millimetres, "100 mm"),
    ] {
        window.harness.state_mut().preferences.lengths = unit;
        window.harness.run();
        assert_eq!(
            window.value(Role::SpinButton, "Length").as_deref(),
            Some(shown)
        );
    }
    let after = &window.harness.state_mut().project.state().project;
    assert!(Arc::ptr_eq(&before, after));
    assert_eq!(window.files.requests().len(), count);
}
