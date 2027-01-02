// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What layouts need whose parts are known.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::GeometryOrigin;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::PublishedParts;
use spwk_catalogue::api::PublishedSet;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::TrackSystemId;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Cutting;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;

use super::*;
use crate::command::Command;
use crate::editor::Editor;

const fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

fn article(key: u8, number: &str, measures: Measures) -> Arc<Article> {
    let geometry = Curve::between(DVec2::ZERO, DVec2::new(100.0, 0.0)).unwrap();
    Arc::new(Article {
        id: ArticleId::from_random([key; 16]),
        numbers: vec![ArticleNumber {
            brand: "Example".to_owned(),
            number: number.to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::new(),
        origin: Origin::Own,
        replaced_by: None,
        sources: Vec::new(),
        track: TrackArticle {
            scale: Scale::new(87.0).unwrap(),
            gauge: mm(16.5),
            systems: vec![system_id(b'7')],
            measures,
            geometry: TrackGeometry::of_curve(geometry),
            geometry_origin: GeometryOrigin::Stated(None),
        },
    })
}

fn straight(key: u8, number: &str) -> Arc<Article> {
    let length = Value::plain(mm(100.0));
    article(key, number, Measures::Straight { length })
}

fn place(editor: &mut Editor, article: &Arc<Article>, row: f64) {
    let command = Command::PlaceArticle {
        article: Arc::clone(article),
        placement: Placement::new(DVec2::new(0.0, row), Angle::ZERO),
        layer: ObjectId::FIRST,
    };
    editor.execute(command).unwrap();
}

/// The numbers and quantities of the articles of `project`.
fn articles(project: &Project) -> Vec<(String, Option<usize>)> {
    let parts = project.parts(&Catalogue::default(), |_| true).into_iter();
    let articles = parts.filter_map(|part| {
        let number = part.kind.article()?.number()?.number.clone();
        Some((number, part.quantity))
    });
    articles.collect()
}

#[test]
fn an_empty_plan_needs_nothing() {
    assert_eq!(
        Project::default().parts(&Catalogue::default(), |_| true),
        []
    );
}

#[test]
fn articles_are_counted_and_sorted_by_number() {
    let mut editor = Editor::new(Project::default());
    let (one, other) = (straight(1, "B2"), straight(2, "A1"));
    for (row, article) in [(0.0, &one), (50.0, &other), (100.0, &one)] {
        place(&mut editor, article, row);
    }
    let expected = [("A1".to_owned(), Some(1)), ("B2".to_owned(), Some(2))];
    assert_eq!(articles(editor.project()), expected);
}

#[test]
fn flex_track_is_counted_as_it_is_sold() {
    let mut editor = Editor::new(Project::default());
    let length = Value::plain(mm(250.0));
    let flex = article(1, "F", Measures::Flex { length });
    for row in 0..5 {
        place(&mut editor, &flex, f64::from(row) * 50.0);
    }
    let parts = editor.project().parts(&Catalogue::default(), |_| true);
    let [part] = parts.as_slice() else {
        panic!("one article gives one part: {parts:?}");
    };
    assert_eq!((part.quantity, part.length), (Some(3), Some(mm(500.0))));
    assert!(matches!(part.kind, PartKind::Flex(_)));
}

#[test]
fn one_run_of_flex_track_may_take_several_pieces() {
    let mut editor = Editor::new(Project::default());
    let length = Value::plain(mm(250.0));
    let article = article(1, "F", Measures::Flex { length });
    let curve = Curve::between(DVec2::ZERO, DVec2::new(600.0, 0.0)).unwrap();
    let layer = editor.project().track().layers()[0].id;
    let command = Command::PlaceFlex {
        article,
        curve,
        layer,
    };
    editor.execute(command).unwrap();
    let parts = editor.project().parts(&Catalogue::default(), |_| true);
    assert_eq!(
        (parts[0].quantity, parts[0].length),
        (Some(3), Some(mm(600.0)))
    );
    editor.undo().unwrap();
    assert_eq!(editor.project().parts(&Catalogue::default(), |_| true), []);
}

#[test]
fn parts_of_a_cut_article_count_as_one() {
    let mut editor = Editor::new(Project::default());
    let article = straight(1, "A1");
    place(&mut editor, &article, 0.0);
    place(&mut editor, &article, 50.0);
    let split = Command::Split {
        piece: editor.project().last_id(),
        point: (30.0, 50.0),
        cutting: Cutting::AnyTrack,
    };
    editor.execute(split).unwrap();
    let expected = [("A1".to_owned(), Some(2))];
    assert_eq!(articles(editor.project()), expected);
}

#[test]
fn a_length_as_sold_that_nobody_knows_gives_no_number() {
    let mut editor = Editor::new(Project::default());
    let length = Value::Unknown;
    place(
        &mut editor,
        &article(1, "F", Measures::Flex { length }),
        0.0,
    );
    let parts = editor.project().parts(&Catalogue::default(), |_| true);
    let quantities: Vec<_> = parts.iter().map(|one| (one.quantity, one.length)).collect();
    assert_eq!(quantities, [(None, Some(mm(100.0)))]);
}

#[test]
fn joints_need_a_joiner_for_each_rail() {
    let mut editor = Editor::new(Project::default());
    let layer = ObjectId::FIRST;
    let curve = |from: f64| {
        let end = DVec2::new(from + 100.0, 0.0);
        Curve::between(DVec2::new(from, 0.0), end).unwrap()
    };
    let curves = vec![curve(0.0), curve(100.0), curve(200.0)];
    editor
        .execute(Command::PlaceFree { curves, layer })
        .unwrap();
    let pieces: Vec<_> = editor
        .project()
        .track()
        .pieces()
        .map(|one| one.id)
        .collect();
    let end = |piece: usize, index| EndpointRef {
        piece: pieces[piece],
        index: EndpointIndex(index),
    };
    let insulate = Command::Insulate(end(0, 1), Insulation::Left);
    editor.execute(insulate).unwrap();
    let part = |kind, quantity, length| Part {
        kind,
        quantity,
        length,
    };
    let expected = [
        part(PartKind::FreeTrack, None, Some(mm(300.0))),
        part(PartKind::RailJoiner(None), Some(3), None),
        part(PartKind::InsulatedRailJoiner(None), Some(1), None),
    ];
    assert_eq!(
        editor.project().parts(&Catalogue::default(), |_| true),
        expected
    );
}

#[test]
fn rests_are_used_before_another_piece_is_cut() {
    for (cuts, sold, count) in [
        (vec![], 100.0, Some(0)),
        (vec![100.0], 100.0, Some(1)),
        (vec![60.0, 60.0, 40.0, 40.0], 100.0, Some(2)),
        (vec![250.0, 50.0], 100.0, Some(3)),
        (vec![33.333_333, 33.333_333, 33.333_333], 100.0, Some(1)),
        (vec![10.0], 0.0, None),
    ] {
        let lengths = cuts.iter().map(|cut| mm(*cut));
        assert_eq!(stock_count(lengths, mm(sold)), count, "{cuts:?} of {sold}");
    }
}

fn system_id(key: u8) -> TrackSystemId {
    let key = char::from(key).to_string().repeat(8);
    format!("{key}-2f5d-4be0-9b8e-3a4d5c6e7f80")
        .parse()
        .unwrap()
}

/// A Catalogue with one track system for each key.
fn catalogue(systems: [(u8, Value<String>, Value<String>); 2]) -> Catalogue {
    let systems = systems.map(|(key, rail_joiner, insulated_rail_joiner)| TrackSystem {
        id: system_id(key),
        brand: format!("Brand {}", char::from(key)),
        names: BTreeMap::new(),
        scale: Scale::new(87.0).unwrap(),
        gauge: Value::Unknown,
        rail_height: Value::Unknown,
        sleeper_length: Value::Unknown,
        sleeper_spacing: Value::Unknown,
        conductors: Value::Unknown,
        track_spacing: Value::Unknown,
        rail_joiner,
        insulated_rail_joiner,
    });
    let set = PublishedSet::new(PublishedParts {
        id: "0f9d7c52-4c37-4d0e-8a55-6f1f0f3b2a10".parse().unwrap(),
        company: "Example".to_owned(),
        licence: "Example".to_owned(),
        range_checked: None,
        sources: Vec::new(),
        systems: systems.to_vec(),
        articles: Vec::new(),
    });
    Catalogue::default().with_published(vec![Arc::new(set.unwrap())])
}

/// A line of track along x: two pieces of system 7, two of system 8, one without an article.
fn line_of_two_systems() -> Editor {
    let mut editor = Editor::new(Project::default());
    let first = straight(1, "A1");
    let mut second = Article::clone(&straight(2, "B2"));
    second.track.systems = vec![system_id(b'8')];
    let second = Arc::new(second);
    for (place, article) in (0_u8..).zip([&first, &first, &second, &second]) {
        let command = Command::PlaceArticle {
            article: Arc::clone(article),
            placement: Placement::new(DVec2::new(f64::from(place) * 100.0, 0.0), Angle::ZERO),
            layer: ObjectId::FIRST,
        };
        editor.execute(command).unwrap();
    }
    let curve = Curve::between(DVec2::new(400.0, 0.0), DVec2::new(450.0, 0.0)).unwrap();
    let free = Command::PlaceFree {
        curves: vec![curve],
        layer: ObjectId::FIRST,
    };
    editor.execute(free).unwrap();
    editor
}

#[test]
fn joiners_are_counted_for_each_track_system() {
    let mut editor = line_of_two_systems();
    let pieces: Vec<_> = editor
        .project()
        .track()
        .pieces()
        .map(|one| one.id)
        .collect();
    for piece in [pieces[0], pieces[2]] {
        let end = EndpointRef {
            piece,
            index: EndpointIndex(1),
        };
        editor
            .execute(Command::Insulate(end, Insulation::Left))
            .unwrap();
    }
    let known = |number: &str| Value::plain(number.to_owned());
    let catalogue = catalogue([
        (b'8', Value::Inapplicable, Value::Unknown),
        (b'7', known("J7"), known("I7")),
    ]);
    let parts = editor.project().parts(&catalogue, |_| true);
    let joiners: Vec<_> = parts
        .iter()
        .filter(|part| part.kind.article().is_none() && part.quantity.is_some())
        .map(|part| {
            let is_insulated = matches!(part.kind, PartKind::InsulatedRailJoiner(_));
            let quantity = part.quantity.unwrap();
            (
                is_insulated,
                part.kind.brand(),
                part.kind.number(),
                quantity,
            )
        })
        .collect();
    let expected = [
        (false, Some("Brand 7"), Some("J7"), 1),
        (true, Some("Brand 7"), Some("I7"), 1),
        (true, Some("Brand 8"), None, 1),
        (false, None, None, 4),
    ];
    assert_eq!(joiners, expected);
}

#[test]
fn a_part_of_the_plan_needs_only_its_own_parts() {
    let editor = line_of_two_systems();
    let pieces: Vec<_> = editor
        .project()
        .track()
        .pieces()
        .map(|one| one.id)
        .collect();
    let is_taken = |piece: &Piece| pieces[..2].contains(&piece.id);
    let parts = editor.project().parts(&Catalogue::default(), is_taken);
    let parts: Vec<_> = parts
        .iter()
        .map(|part| (part.kind.number(), part.quantity))
        .collect();
    assert_eq!(parts, [(Some("A1"), Some(2)), (None, Some(2))]);
}
