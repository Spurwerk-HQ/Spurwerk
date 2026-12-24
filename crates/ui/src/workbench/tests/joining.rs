// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Joining free ends, cutting articles and the preview of new track.

use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::PublishedSet;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::sample_published_parts;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;
use spwk_track::api::Source;

use super::*;

const LAYER: ObjectId = ObjectId::FIRST;

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

/// A window over what `editor` holds, with everything selected.
fn all_selected(editor: Editor, catalogue: Catalogue, language: &str) -> Window {
    let mut window = Start {
        project: ProjectState {
            project: Arc::new(editor.project().clone()),
            catalogue: Arc::new(catalogue),
            ..ProjectState::default()
        },
        preferences: in_language(language),
        size: smallest(1.0),
        ..Start::default()
    }
    .open();
    window.files.change(|content| content.editor = Some(editor));
    window.press(Modifiers::COMMAND, Key::A);
    window
}

/// A straight along the x axis up to the origin and one that begins at `start`.
fn two_straights(start: Pose, minimum: Option<f64>, language: &str) -> Window {
    let mut editor = Editor::new(Project::default());
    let settings = editor.project().settings().clone();
    let settings = settings.with_minimum_radius(minimum.map(mm)).unwrap();
    editor.execute(Edit::ChangeSettings(settings)).unwrap();
    let first = Curve::between((-100.0, 0.0).into(), (0.0, 0.0).into()).unwrap();
    let curves = vec![first, Curve::straight(start, mm(100.0)).unwrap()];
    let layer = LAYER;
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    all_selected(editor, Catalogue::default(), language)
}

fn pose(x: f64, y: f64, degrees: f64) -> Pose {
    Pose::new((x, y).into(), Angle::from_degrees(degrees))
}

impl Window {
    /// The text of the toast, which stays after its first frames.
    pub(super) fn told(&mut self, part: &str) -> usize {
        self.harness.run_steps(3);
        self.harness.query_all_by_value(part).count()
    }

    pub(super) fn shown_track(&self) -> usize {
        let workbench = self.harness.state();
        let dialog = workbench.dialog.as_ref();
        dialog.map_or(0, |dialog| dialog.preview().len())
    }
}

#[test]
fn joining_offers_the_curves_that_fit() {
    for language in LANGUAGES {
        let mut window = two_straights(pose(400.0, 100.0, 90.0), None, language);
        let label = window.text("command-join-track");
        let menu = window.text("menu-track");
        window.go_to_item(&menu, &label);
        window.press(Modifiers::NONE, Key::Enter);
        assert!(window.has_dialog());
        let dialog = window.harness.get_by_role(Role::Dialog).rect();
        assert_fits_in(&window, dialog, language);
        assert_eq!(window.shown_track(), 2);
        let (kind, bent) = (window.text("join-kind"), window.text("join-bent"));
        window.pick_text(&kind, &bent);
        assert_eq!(window.shown_track(), 1);
        let button = window.text("join-apply");
        window.confirm(&button);
        assert!(!window.has_dialog());
        assert_eq!(window.shown_track(), 0);
        let [pieces, connections, _] = window.count();
        assert_eq!([pieces, connections], [3, 2]);
    }
}

#[test]
fn joining_keeps_the_minimum_radius() {
    let mut window = two_straights(pose(400.0, 100.0, 90.0), Some(100.0), "en-GB");
    window.run_track("Join");
    assert!(!window.has_dialog());
    let [pieces, connections, _] = window.count();
    assert_eq!([pieces, connections], [4, 3]);

    let mut window = two_straights(pose(400.0, 100.0, 90.0), Some(150.0), "en-GB");
    window.run_track("Join");
    assert!(!window.has_dialog());
    assert_eq!(window.count()[..2], [2, 0]);
    let refusal = window.text("refused-too-tight");
    assert_eq!(window.told(&refusal), 1);
}

#[test]
fn a_small_gap_closes_by_moving_track_and_the_app_says_how_far() {
    let mut window = two_straights(pose(3.0, 0.0, 2.0), None, "en-GB");
    window.run_track("Join");
    assert!(!window.has_dialog());
    assert_eq!(window.count()[..2], [2, 1]);
    let told = "Joined: one piece moved by 3\u{a0}mm and turned by 2.0°.";
    assert_eq!(window.told(told), 1);
}

/// A Project with one straight article of the invented track system.
fn with_article() -> Editor {
    let mut editor = Editor::new(Project::default());
    let articles = sample_published_parts().articles.into_iter();
    let mut straights =
        articles.filter(|article| matches!(article.track.measures, Measures::Straight { .. }));
    let place = Edit::PlaceArticle {
        article: Arc::new(straights.next().unwrap()),
        placement: Placement::IDENTITY,
        layer: LAYER,
    };
    editor.execute(place).unwrap();
    editor
}

#[test]
fn parallel_track_starts_with_the_distance_of_the_track_system() {
    let set = PublishedSet::new(sample_published_parts()).unwrap();
    let catalogue = Catalogue::default().with_published(vec![Arc::new(set)]);
    let mut window = all_selected(with_article(), catalogue, "en-GB");
    window.run_track("Parallel track…");
    let distance = window.value(Role::SpinButton, "Distance");
    assert_eq!(distance.as_deref(), Some("62 mm"));
    let origin = window.value(Role::ComboBox, "Standard distance");
    assert_eq!(origin.as_deref(), Some("Example track (track system)"));
    assert_eq!(window.shown_track(), 1);
    window.pick_text("Number of tracks", "3");
    assert_eq!(window.shown_track(), 3);
}

#[test]
fn an_article_is_cut_only_after_the_user_said_so() {
    let editor = with_article();
    let mut window = all_selected(editor, Catalogue::default(), "en-GB");
    window.run_track("Cut in the middle");
    let dialog = window.harness.get_by_role(Role::AlertDialog).rect();
    assert_fits_in(&window, dialog, "cut");
    window.press(Modifiers::NONE, Key::Escape);
    assert!(window.harness.query_by_role(Role::AlertDialog).is_none());
    assert_eq!(window.count()[..2], [1, 0]);

    window.run_track("Cut in the middle");
    window.confirm("Cut");
    assert_eq!(window.count()[..2], [2, 1]);
    let project = Arc::clone(&window.harness.state_mut().project.state().project);
    let mut sources = project.track().pieces().map(|piece| piece.source);
    assert!(sources.all(|source| matches!(source, Source::Cut(_))));
    assert!(!window.can_run_track("Make one piece"));
}

#[test]
fn the_object_list_tells_which_rails_are_insulated() {
    let mut editor = Editor::new(Project::default());
    let straight = |x: f64| Curve::between((x, 0.0).into(), (x + 100.0, 0.0).into()).unwrap();
    let curves = vec![straight(0.0), straight(100.0), straight(200.0)];
    let layer = LAYER;
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    let pieces = editor.project().track().pieces();
    let last = pieces.last().unwrap().id;
    let mut ends = editor.project().track().connections_of(last);
    let end: EndpointRef = ends.next().unwrap().0;
    drop(ends);
    let insulate = Edit::Insulate(end, Insulation::Left);
    editor.execute(insulate).unwrap();
    let mut window = Start {
        project: ProjectState {
            project: Arc::new(editor.project().clone()),
            ..ProjectState::default()
        },
        size: Vec2::new(1400.0, 700.0),
        ..Start::default()
    }
    .open();
    window.harness.run();
    let cells = |label: &str| {
        let cells = window
            .harness
            .query_all_by_role_and_label(Role::GridCell, label);
        cells.count()
    };
    assert_eq!(cells("Left rail insulated"), 1);
    assert_eq!(cells("Right rail insulated"), 1);
}
