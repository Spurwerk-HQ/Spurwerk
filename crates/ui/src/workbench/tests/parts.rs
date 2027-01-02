// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts that the layout needs in their panel.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::PublishedSet;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_testkit::api::sample_published_parts;

use super::*;

pub(super) fn article(key: u8, number: &str, measures: Measures, origin: Origin) -> Arc<Article> {
    let name = |tag: &str, name: &str| (tag.to_owned(), format!("{name} {number}"));
    Arc::new(Article {
        id: ArticleId::from_random([key; 16]),
        numbers: vec![ArticleNumber {
            brand: "Example".to_owned(),
            number: number.to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::from([name("en-GB", "Track"), name("de-DE", "Gleis")]),
        origin,
        replaced_by: None,
        sources: Vec::new(),
        track: TrackArticle::derived(
            Scale::new(87.0).unwrap(),
            Length::from_millimetres(16.5),
            measures,
        )
        .unwrap(),
    })
}

/// A Project that needs `count` different articles.
pub(super) fn many_articles(count: u8) -> ProjectState {
    let mut editor = Editor::new(Project::default());
    for key in 1..=count {
        let length = Value::plain(Length::from_millimetres(100.0));
        let measures = Measures::Straight { length };
        let place = Edit::PlaceArticle {
            article: article(key, &format!("G{key}"), measures, Origin::Own),
            placement: Placement::new((0.0, f64::from(key) * 60.0).into(), Angle::ZERO),
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
    }
    ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    }
}

/// A Project with own, flexible, third-party and free track.
pub(super) fn mixed_track() -> ProjectState {
    let length = |value| Value::plain(Length::from_millimetres(value));
    let straight = |value| Measures::Straight {
        length: length(value),
    };
    let flex = Measures::Flex {
        length: length(900.0),
    };
    let third_party = Origin::ThirdParty(ThirdPartySource {
        tool: "XTrackCAD".to_owned(),
        collection: "Example H0".to_owned(),
        licence: None,
        version: "1".to_owned(),
    });
    let mut editor = Editor::new(Project::default());
    let layer = ObjectId::FIRST;
    for (row, article) in [
        article(1, "G1", straight(200.0), Origin::Own),
        article(1, "G1", straight(200.0), Origin::Own),
        article(2, "F9", flex, Origin::Own),
        article(3, "S5", straight(100.0), third_party),
    ]
    .into_iter()
    .enumerate()
    {
        let row = f64::from(u8::try_from(row).unwrap()) * 60.0;
        let placement = Placement::new((0.0, row).into(), Angle::ZERO);
        let place = Edit::PlaceArticle {
            article,
            placement,
            layer,
        };
        editor.execute(place).unwrap();
    }
    let free = |from: f64| Curve::between((from, 300.0).into(), (from + 100.0, 300.0).into());
    let curves = vec![free(0.0).unwrap(), free(100.0).unwrap()];
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    }
}

pub(super) fn open(language: &str, project: ProjectState) -> Window {
    let mut window = Start {
        project,
        preferences: in_language(language),
        size: Vec2::new(1100.0, 600.0),
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Num3);
    window
}

impl Window {
    /// The texts of all cells, row by row.
    pub(super) fn cells(&self) -> Vec<String> {
        let cells = self.harness.query_all_by_role(Role::GridCell);
        let labels = cells.map(|cell| cell.accesskit_node().label().unwrap_or_default());
        labels.collect()
    }
}

#[test]
fn the_parts_are_listed_in_both_languages() {
    for (language, expected) in [
        (
            "en-GB",
            [
                ["1", "Track F9", "F9", "Example", "900\u{a0}mm", "None", ""],
                ["2", "Track G1", "G1", "Example", "", "None", ""],
                [
                    "1",
                    "Article from XTrackCAD, Example H0",
                    "S5",
                    "Example",
                    "",
                    "None",
                    "",
                ],
                [
                    "",
                    "Track without an article",
                    "",
                    "",
                    "200\u{a0}mm",
                    "",
                    "",
                ],
                [
                    "2",
                    "Rail joiner, system unknown",
                    "Unknown",
                    "",
                    "",
                    "None",
                    "",
                ],
            ],
        ),
        (
            "de-DE",
            [
                [
                    "1",
                    "Gleis F9",
                    "F9",
                    "Example",
                    "900\u{a0}mm",
                    "Keiner",
                    "",
                ],
                ["2", "Gleis G1", "G1", "Example", "", "Keiner", ""],
                [
                    "1",
                    "Artikel aus XTrackCAD, Example H0",
                    "S5",
                    "Example",
                    "",
                    "Keiner",
                    "",
                ],
                ["", "Gleis ohne Artikel", "", "", "200\u{a0}mm", "", ""],
                [
                    "2",
                    "Schienenverbinder, System unbekannt",
                    "Unbekannt",
                    "",
                    "",
                    "Keiner",
                    "",
                ],
            ],
        ),
    ] {
        let window = open(language, mixed_track());
        assert_eq!(window.cells(), expected.concat(), "{language}");
    }
}

#[test]
fn the_list_counts_a_layer_or_the_selection() {
    let mut project = mixed_track();
    let mut editor = Editor::new(Project::clone(&project.project));
    editor.execute(Edit::AddLayer("Yard".to_owned())).unwrap();
    let yard = editor.project().track().layers()[1].id;
    let first = editor.project().track().pieces().next().unwrap().id;
    let first = BTreeSet::from([first]);
    let away = Edit::MoveToLayer {
        pieces: first,
        layer: yard,
    };
    editor.execute(away).unwrap();
    project.project = Arc::new(editor.project().clone());
    let mut window = open("en-GB", project);
    let row = ["1", "Track G1", "G1", "Example", "", "None", ""];
    window.pick_text("Parts for", "Yard");
    assert_eq!(window.cells(), row);
    window.pick_text("Parts for", "Selection");
    assert!(window.shows("No track is selected."));
    window.press(Modifiers::COMMAND, Key::Num1);
    {
        let list = window.harness.get_all_by_role(Role::GridCell);
        let mut cells =
            list.filter(|cell| cell.accesskit_node().label().as_deref() == Some("Yard"));
        cells.next_back().unwrap().click();
    }
    window.harness.run();
    assert_eq!(window.selected_pieces(), 1);
    window.press(Modifiers::COMMAND, Key::Num3);
    assert_eq!(window.cells(), row);
}

#[test]
fn joiners_are_named_for_their_track_system() {
    for (language, expected) in [
        (
            "en-GB",
            [
                "2",
                "Rail joiner for Example track",
                "J1",
                "Example",
                "",
                "None",
                "",
            ],
        ),
        (
            "de-DE",
            [
                "2",
                "Schienenverbinder für Beispielgleis",
                "J1",
                "Example",
                "",
                "Keiner",
                "",
            ],
        ),
    ] {
        let parts = sample_published_parts();
        let straight = parts
            .articles
            .iter()
            .find(|article| matches!(article.track.measures, Measures::Straight { .. }));
        let straight = Arc::new(straight.unwrap().clone());
        let length = straight.track.geometry.length().millimetres();
        let mut editor = Editor::new(Project::default());
        for x in [0.0, length] {
            let place = Edit::PlaceArticle {
                article: Arc::clone(&straight),
                placement: Placement::new((x, 0.0).into(), Angle::ZERO),
                layer: ObjectId::FIRST,
            };
            editor.execute(place).unwrap();
        }
        let published = vec![Arc::new(PublishedSet::new(parts).unwrap())];
        let project = ProjectState {
            project: Arc::new(editor.project().clone()),
            catalogue: Arc::new(Catalogue::default().with_published(published)),
            ..ProjectState::default()
        };
        let cells = open(language, project).cells();
        assert_eq!(cells.get(7..), Some(expected.map(str::to_owned).as_slice()));
    }
}

#[test]
fn a_plan_without_track_says_so() {
    let window = open("en-GB", ProjectState::default());
    window
        .harness
        .get_by_label("The plan has no track that needs parts.");
}

#[cfg(windows)]
#[test]
fn the_list_looks_as_agreed() {
    let mut window = open("de-DE", mixed_track());
    draw_alone(|| window.harness.snapshot("parts"));
}
