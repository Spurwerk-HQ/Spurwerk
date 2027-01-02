// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Taking other versions of placed articles from the Catalogue.

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::PublishedSet;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Placement;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::sample_published_parts;

use super::*;
use crate::project_desk::ProjectAccess;

/// How much longer straights are in the Catalogue than in the Project.
const LONGER: f64 = 5.0;

fn catalogue(change: impl Fn(&mut Article)) -> Catalogue {
    let mut parts = sample_published_parts();
    parts.articles.iter_mut().for_each(change);
    let set = PublishedSet::new(parts).unwrap();
    Catalogue::default().with_published(vec![Arc::new(set)])
}

/// Makes a straight longer and says of a curve that its radius is another one.
fn change(article: &mut Article) {
    let mut measures = article.track.measures.clone();
    if let Measures::Straight {
        length: Value::Known { value, .. },
    } = &mut measures
    {
        *value = *value + Length::from_millimetres(LONGER);
    } else if let Measures::Curve {
        radius: Value::Known { value, .. },
        ..
    } = &mut measures
    {
        *value = *value + Length::from_millimetres(1.0);
    } else {
        return;
    }
    let track = &article.track;
    let derived = TrackArticle::derived(track.scale, track.gauge, measures).unwrap();
    article.track = TrackArticle {
        systems: track.systems.clone(),
        ..derived
    };
}

/// A window over two joined straights and a curve, with the dialog open.
fn open(offered: Catalogue, language: &str, size: Vec2) -> Window {
    let mut editor = Editor::new(Project::default());
    let known = catalogue(|_| {});
    let straight =
        |article: &&Arc<Article>| matches!(article.track.measures, Measures::Straight { .. });
    let straight = known.articles().find(straight).unwrap();
    let curve = |article: &&Arc<Article>| matches!(article.track.measures, Measures::Curve { .. });
    let curve = known.articles().find(curve).unwrap();
    let length = straight.track.geometry.length().millimetres();
    for (article, x, y) in [
        (straight, 0.0, 0.0),
        (straight, length, 0.0),
        (curve, 0.0, 300.0),
    ] {
        let place = Edit::PlaceArticle {
            article: Arc::clone(article),
            placement: Placement::new((x, y).into(), Angle::ZERO),
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
    }
    let mut window = Start {
        project: ProjectState {
            project: Arc::new(editor.project().clone()),
            catalogue: Arc::new(offered),
            ..ProjectState::default()
        },
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open();
    window.files.change(|content| content.editor = Some(editor));
    let (menu, command) = (
        window.text("menu-file"),
        window.text("command-update-articles"),
    );
    window.go_to_item(&menu, &command);
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
    window
}

impl Window {
    fn changes(&self) -> Vec<String> {
        let table = self.text("update-list");
        let table = self.harness.get_by_role_and_label(Role::Grid, &table);
        let cells = table.query_all_by_role(Role::GridCell);
        let cells: Vec<_> = cells
            .map(|cell| cell.accesskit_node().label().unwrap_or_default())
            .collect();
        cells.chunks(4).map(|row| row.join(" | ")).collect()
    }
}

#[test]
fn the_dialog_names_lost_joints_first_and_then_every_changed_value() {
    let mut window = open(catalogue(change), "en-GB", Vec2::new(1200.0, 800.0));
    assert_eq!(
        window.changes(),
        [
            "Straight 2, G230 and Straight 3, G230 | Joint | Joined | Comes apart",
            "G230 | Length | 230\u{a0}mm | 235\u{a0}mm",
            "G230 | Length of the track | 230\u{a0}mm | 235\u{a0}mm",
            "R360 | Radius | 360\u{a0}mm | 361\u{a0}mm",
            "R360 | Length of the track | 188.5\u{a0}mm | 189.02\u{a0}mm",
        ]
    );
    assert_eq!(window.files.requests().len(), 0);
    window.pick_text("Articles", "R360");
    assert_eq!(window.changes().len(), 2);
    window.confirm("Update");
    assert!(!window.has_dialog());
    let [pieces, connections, _] = window.count();
    assert_eq!([pieces, connections], [3, 1]);

    let label = window.text("command-update-articles");
    window.go_to_item("File", &label);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.changes().len(), 3);
    window.confirm("Update");
    assert_eq!(window.count()[1], 0);
}

#[test]
fn nothing_is_offered_when_the_catalogue_holds_the_same_or_nothing() {
    for offered in [catalogue(|_| {}), Catalogue::default()] {
        let mut window = open(offered, "en-GB", smallest(1.0));
        let text = window.text("update-nothing");
        window.harness.get_by_label(&text);
        assert!(window.harness.query_by_label("Update").is_none());
        window.press(Modifiers::NONE, Key::Escape);
        assert!(!window.has_dialog());
        assert_eq!(window.files.requests().len(), 0);
    }
}

#[test]
fn a_change_of_the_names_or_the_sources_alone_is_told() {
    let size = Vec2::new(1200.0, 800.0);
    let offered = catalogue(|article| {
        let name = "Another name".to_owned();
        article.names.insert("en".to_owned(), name);
    });
    let changes = open(offered, "en-GB", size).changes();
    assert_eq!(
        changes,
        [
            "G230 | Name | Straight | Another name",
            "R360 | Name | Curve | Another name",
        ]
    );

    let offered = catalogue(|article| {
        for source in &mut article.sources {
            Arc::make_mut(source).edition = Some("2027".to_owned());
        }
    });
    let same = "All values are the same";
    let changes = open(offered, "en-GB", size).changes();
    assert_eq!(changes[0], format!("G230 | Sources | {same} | {same}"));
}

#[test]
fn a_read_only_project_is_not_updated() {
    let mut window = Start {
        project: ProjectState {
            access: ProjectAccess::ReadOnly(Vec::new()),
            ..ProjectState::default()
        },
        ..Start::default()
    }
    .open();
    let label = window.text("command-update-articles");
    assert!(!window.is_item_enabled("File", &label));
}

#[test]
fn the_dialog_fits_the_smallest_window_in_every_language() {
    for language in LANGUAGES {
        let window = open(catalogue(change), language, smallest(1.0));
        let dialog = window.harness.get_by_role(Role::Dialog).rect();
        assert_fits_in(&window, dialog, language);
    }
}

#[cfg(windows)]
#[test]
fn the_dialog_looks_as_designed() {
    let mut window = open(catalogue(change), "de-DE", Vec2::new(900.0, 600.0));
    draw_alone(|| window.harness.snapshot("update-articles"));
}
