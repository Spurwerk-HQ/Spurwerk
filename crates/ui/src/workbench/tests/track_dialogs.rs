// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs for parallel track, for easements and for shapes.

use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::ShapeKind;
use spwk_geometry::api::Side;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;

use super::*;

/// A Project in H0 with a straight of 500 mm and an arc of 90° to the left behind it.
fn bend() -> Editor {
    let mm = Length::from_millimetres;
    let mut editor = Editor::new(Project::default());
    let settings = editor.project().settings().clone();
    let settings = settings
        .with_scale(Scale::new(87.0))
        .with_gauge(Some(mm(16.5)))
        .unwrap();
    editor.execute(Edit::ChangeSettings(settings)).unwrap();
    let start = Pose::new((0.0, 0.0).into(), Angle::ZERO);
    let straight = Curve::straight(start, mm(500.0)).unwrap();
    let quarter = Angle::from_degrees(90.0);
    let arc = Curve::arc(straight.end(), mm(600.0), Side::Left, quarter).unwrap();
    let place = Edit::PlaceFree {
        curves: vec![straight, arc],
        layer: ObjectId::FIRST,
    };
    editor.execute(place).unwrap();
    editor
}

/// The kind of every curve of the track.
fn kinds(window: &mut Window) -> Vec<ShapeKind> {
    let curves = window.curves();
    curves.iter().map(|curve| curve.shape().kind()).collect()
}

/// The window with both pieces selected and the dialog of `command` over it.
fn open(command: &'static str, language: &str, size: Vec2) -> Window {
    let editor = bend();
    let mut window = Start {
        project: ProjectState {
            project: Arc::new(editor.project().clone()),
            ..ProjectState::default()
        },
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open();
    window.files.change(|content| content.editor = Some(editor));
    window.press(Modifiers::COMMAND, Key::A);
    window.open_track_dialog(command);
    window
}

impl Window {
    fn open_track_dialog(&mut self, command: &'static str) {
        let (menu, command) = (self.text("menu-track"), self.text(command));
        self.go_to_item(&menu, &command);
        self.press(Modifiers::NONE, Key::Enter);
        assert!(self.has_dialog());
    }

    pub(super) fn confirm(&mut self, button: &str) {
        self.harness
            .get_by_role_and_label(Role::DefaultButton, button)
            .click_accesskit();
        // Validation can change the scrollbar before the dialog settles.
        self.harness.run_steps(2);
        self.harness.run();
    }

    fn curves(&mut self) -> Vec<Curve> {
        let state = self.harness.state_mut().project.state();
        let pieces = state.project.track().pieces();
        pieces.flat_map(|piece| piece.curves()).collect()
    }
}

#[test]
fn parallel_track_starts_with_the_distance_of_the_scale() {
    let mut window = open("command-parallel-track", "en-GB", smallest(1.0));
    let distance = window.value(Role::SpinButton, "Distance");
    assert_eq!(distance.as_deref(), Some("46 mm"));
    window.pick_text("Standard distance", "Station (NEM 112)");
    let origin = "NEM 112, edition 2024, read on";
    assert_eq!(
        window.harness.query_all_by_label_contains(origin).count(),
        1
    );
    window.pick_text("Number of tracks", "2");
    window.confirm("Lay track");
    assert!(!window.has_dialog());
    let [pieces, connections, _] = window.count();
    assert_eq!([pieces, connections], [6, 3]);
    let radii = window.curves();
    let radii = radii.iter().filter_map(|curve| curve.tightest().radius());
    let radii: Vec<_> = radii.map(|radius| radius.millimetres().round()).collect();
    assert_eq!(radii, [600.0, 548.0, 496.0]);
}

#[test]
fn track_beyond_the_centre_of_a_curve_is_not_laid() {
    let mut window = open("command-parallel-track", "en-GB", smallest(1.0));
    window.pick_text("Number of tracks", "12");
    window.pick_text("Standard distance", "Station (NEM 112)");
    window.confirm("Lay track");
    assert!(window.has_dialog());
    assert_eq!(
        window
            .harness
            .query_all_by_label_contains("too tight")
            .count(),
        1
    );
    window.pick_text("Side", "Right");
    window.confirm("Lay track");
    assert!(!window.has_dialog());
    assert_eq!(window.count()[0], 26);
}

#[test]
fn an_easement_is_added_shown_again_and_taken_away() {
    let mut window = open("command-ease-track", "en-GB", smallest(1.0));
    let kind = window.value(Role::ComboBox, "Easement");
    assert_eq!(kind.as_deref(), Some("Normal"));
    let origin = "NEM 113 for the gauge of the Project (edition 2016";
    assert_eq!(
        window.harness.query_all_by_label_contains(origin).count(),
        1
    );
    // sqrt(24 · 9 mm · 600 mm)
    let shown = window.harness.query_all_by_label_contains("Length 360");
    assert_eq!(shown.count(), 1);
    window.confirm("Apply");
    let [pieces, connections, _] = window.count();
    assert_eq!([pieces, connections], [3, 2]);

    window.open_track_dialog("command-ease-track");
    let kind = window.value(Role::ComboBox, "Easement");
    assert_eq!(kind.as_deref(), Some("Clothoid of your own length"));
    let length = window.value(Role::SpinButton, "Length");
    assert_eq!(length.as_deref(), Some("360 mm"));
    window.pick_text("Easement", "None");
    window.confirm("Apply");
    let [pieces, connections, _] = window.count();
    assert_eq!([pieces, connections], [2, 1]);
}

#[test]
fn a_circle_closes_and_an_arc_goes_on_at_the_free_end() {
    let mut window = track::editing();
    window.open_track_dialog("command-new-shape");
    window.pick_text("Shape", "Circle");
    window.confirm("Lay track");
    assert_eq!(window.count(), [2, 2, 2]);

    let mut window = track::editing();
    window.run_track("Add straight");
    window.open_track_dialog("command-new-shape");
    window.pick_text("Shape", "Arc around a centre");
    window.confirm("Lay track");
    assert_eq!(window.count(), [2, 1, 1]);
    assert_eq!(kinds(&mut window), [ShapeKind::Straight, ShapeKind::Arc]);
}

#[test]
fn a_piece_gets_another_shape_and_the_way_back() {
    let mut window = track::editing();
    window.run_track("Add curve to the left");
    let changes = [
        ("Bézier curve", ShapeKind::Bezier),
        ("Clothoid", ShapeKind::Clothoid),
        ("Arc between two ends", ShapeKind::Arc),
    ];
    for (name, kind) in changes {
        window.open_track_dialog("command-change-shape");
        window.pick_text("Shape", name);
        let hints = window.harness.query_all_by_label_contains("another way");
        assert_eq!(hints.count(), 0, "{name}");
        window.confirm("Apply");
        assert_eq!(kinds(&mut window), [kind]);
    }
    window.open_track_dialog("command-change-shape");
    window.pick_text("Shape", "Straight");
    let hints = window
        .harness
        .query_all_by_label_contains("cannot follow the piece");
    assert_eq!(hints.count(), 1);
    window.confirm("Apply");
    assert!(
        window.has_dialog(),
        "nothing is applied before a measure changes"
    );
    window.wish("Length", "150");
    let hints = window
        .harness
        .query_all_by_label_contains("another way than before");
    assert_eq!(hints.count(), 1);
    window.confirm("Apply");
    assert_eq!(kinds(&mut window), [ShapeKind::Straight]);
}

#[test]
fn one_piece_has_parallels_but_no_easement() {
    let mut window = track::editing();
    assert!(!window.can_run_track("Parallel track…"));
    window.run_track("Add straight");
    assert!(window.can_run_track("Parallel track…"));
    assert!(!window.can_run_track("Easement…"));
}

#[test]
fn the_dialogs_fit_the_smallest_window_in_every_language() {
    let commands = [
        "command-parallel-track",
        "command-ease-track",
        "command-new-shape",
    ];
    for command in commands {
        for language in LANGUAGES {
            let mut window = open(command, language, smallest(1.0));
            let case = format!("{command} in {language}");
            for _ in 0..8 {
                let dialog = window.harness.get_by_role(Role::Dialog).rect();
                assert_fits_in(&window, dialog, &case);
                window.press(Modifiers::NONE, Key::Tab);
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn track_dialogs_look() {
    let size = Vec2::new(800.0, 600.0);
    let mut window = open("command-parallel-track", "de-DE", size);
    draw_alone(|| window.harness.snapshot("parallel-track"));
    window.press(Modifiers::NONE, Key::Escape);
    window.open_track_dialog("command-ease-track");
    draw_alone(|| window.harness.snapshot("easement"));
    window.press(Modifiers::NONE, Key::Escape);
    window.open_track_dialog("command-new-shape");
    window.pick_text("Form", "Klothoide");
    draw_alone(|| window.harness.snapshot("shape"));
}
