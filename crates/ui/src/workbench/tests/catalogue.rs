// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Choosing articles in the panel "Catalogue" and placing them.

use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;

use crate::project_desk::ProjectAccess;

use super::imports::having;
use super::imports::set;
use super::*;

fn open(project: ProjectState, language: &str) -> Window {
    let mut window = Start {
        project,
        preferences: in_language(language),
        size: Vec2::new(1200.0, 800.0),
        ..Start::default()
    }
    .open();
    let title = window.text("panel-catalogue");
    window.click_on(Role::Tab, &title);
    window
}

pub(super) fn with_articles() -> ProjectState {
    having(&[set("Example track", "a")])
}

impl Window {
    fn articles(&self) -> Vec<String> {
        let table = self.text("catalogue-articles");
        let table = self.harness.get_by_role_and_label(Role::Grid, &table);
        let cells = table.query_all_by_role(Role::GridCell);
        let cells = cells.map(|cell| cell.accesskit_node().label().unwrap_or_default());
        cells.collect()
    }

    /// Waits for the catalogue and its panel to scroll, then checks that repainting stops.
    pub(super) fn settle_catalogue_focus(&mut self) {
        self.harness.run_steps(4);
        self.harness.run();
    }

    pub(super) fn search(&mut self, text: &str) {
        let name = self.text("catalogue-search");
        let field = self.harness.get_by_role_and_label(Role::SearchInput, &name);
        field.focus();
        self.settle_catalogue_focus();
        let field = self.harness.get_by_role_and_label(Role::SearchInput, &name);
        field.type_text(text);
        self.harness.run();
    }

    /// Takes the first article that the search for `text` finds.
    fn take(&mut self, text: &str) {
        self.search(text);
        self.press(Modifiers::NONE, Key::ArrowDown);
        self.press(Modifiers::NONE, Key::Enter);
    }
}

#[test]
fn typing_narrows_the_list_and_enter_takes_the_article_to_the_plan() {
    let mut window = open(with_articles(), "en-GB");
    let straights = [
        "S1",
        "Straight S1",
        "Example",
        "S2",
        "Straight S2",
        "Example",
    ];
    assert_eq!(window.articles(), straights);
    window.take("s2");
    assert_eq!(window.articles(), ["S2", "Straight S2", "Example"]);
    window.harness.get_by_label("S2: turned 0.0°");
    window.press(Modifiers::COMMAND, Key::R);
    window.harness.get_by_label("S2: turned -15.0°");

    window.press(Modifiers::NONE, Key::Enter);
    let requests = window.files.requests();
    let [request] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert!(request.starts_with("Edit PlaceArticle"), "{request}");
    assert!(request.contains("number: \"S2\""), "{request}");
    window.press(Modifiers::NONE, Key::Escape);
    assert_eq!(
        window.harness.query_all_by_label_contains("turned").count(),
        0
    );
}

#[test]
fn the_selection_turns_about_its_middle() {
    let mut editor = Editor::new(Project::default());
    let curves = vec![Curve::between((0.0, 0.0).into(), (100.0, 0.0).into()).unwrap()];
    let layer = ObjectId::FIRST;
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    let state = ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    };
    let mut window = open(state, "en-GB");
    assert!(!window.is_item_enabled("Track", "Turn left"));
    window.press(Modifiers::COMMAND, Key::A);
    window.press(Modifiers::COMMAND | Modifiers::SHIFT, Key::R);
    let requests = window.files.requests();
    let [request] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert!(request.starts_with("Edit Move"), "{request}");
}

#[test]
fn the_size_of_the_project_is_chosen_until_the_user_chooses() {
    let settings = |ratio, gauge| {
        let settings = ProjectSettings::default().with_scale(Scale::new(ratio));
        let gauge = Some(Length::from_millimetres(gauge));
        let mut editor = Editor::new(Project::default());
        let settings = settings.with_gauge(gauge).unwrap();
        editor.execute(Edit::ChangeSettings(settings)).unwrap();
        Arc::new(editor.project().clone())
    };
    for (project, expected) in [
        (settings(87.0, 16.5), "H0, 16.5\u{a0}mm"),
        (settings(87.1, 16.535), "H0, 16.5\u{a0}mm"),
        (settings(160.0, 9.0), "All sizes"),
    ] {
        let state = ProjectState {
            project,
            ..with_articles()
        };
        let window = open(state, "en-GB");
        let field = window.harness.get_by_role_and_label(Role::ComboBox, "Size");
        assert_eq!(field.accesskit_node().value().as_deref(), Some(expected));
        assert_eq!(window.articles().len(), 6);
    }
}

#[test]
fn an_empty_catalogue_leads_to_the_import() {
    let mut window = open(ProjectState::default(), "en-GB");
    window.click("Imported articles…");
    assert!(window.has_dialog());
}

#[test]
fn a_version_that_is_missing_cannot_be_mixed_with_another() {
    let [old, new] = ["a", "b"].map(|version| set("Example track", version));
    let mut editor = Editor::new(Project::default());
    let article = Arc::clone(old.articles().next().unwrap());
    let number = article.number().unwrap().number.clone();
    let place = Edit::PlaceArticle {
        article,
        placement: spwk_geometry::api::Placement::IDENTITY,
        layer: ObjectId::FIRST,
    };
    editor.execute(place).unwrap();
    let state = ProjectState {
        project: Arc::new(editor.project().clone()),
        ..having(&[new])
    };
    let mut window = open(state, "en-GB");
    window.take(&number);
    assert!(window.shows("The Project uses another version of this article"));
    assert_eq!(window.files.requests().len(), 0);
}

#[test]
fn a_project_that_takes_no_track_says_why() {
    let state = ProjectState {
        access: ProjectAccess::ReadOnly(Vec::new()),
        ..with_articles()
    };
    let mut window = open(state, "en-GB");
    assert!(window.shows("This Project is read-only"));
    window.take("s1");
    assert_eq!(
        window.harness.query_all_by_label_contains("turned").count(),
        0
    );
}

#[cfg(windows)]
#[test]
fn the_panel_and_the_piece_in_hand_look_as_agreed() {
    let mut window = open(with_articles(), "de-DE");
    window.take("s2");
    draw_alone(|| window.harness.snapshot("catalogue"));
}
