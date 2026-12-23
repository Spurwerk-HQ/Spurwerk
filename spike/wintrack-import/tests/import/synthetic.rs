// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A small synthetic plan: three straight pieces, a turnout, flex track, a label and a tree.

use std::f32::consts::PI;

use spwk_spike_wintrack_import::{
    ArticleId, ArticleNumber, ArticleShapes, Content, Definition, Endpoint, EndpointSource, Issue,
    Layer, Layout, ObjectNumber, ParseError, PlacedObject, Plan, Pose, Preview, Shape, render_svg,
};

use crate::encode::encode;

const STRAIGHT: ArticleId = ArticleId(5118);
const TURNOUT: ArticleId = ArticleId(5322);
const TREE: ArticleId = ArticleId(943);
const FLEX: ArticleId = ArticleId(55001);
const LABEL: ArticleId = ArticleId(55002);
const TOLERANCE: f64 = 0.01;

fn object(
    article: ArticleId,
    (x, y, heading): (f32, f32, f32),
    connections: &[u16],
) -> PlacedObject {
    PlacedObject {
        article,
        x,
        y,
        heading,
        anchor: 0,
        layer: 0,
        flags: 2,
        height: 0,
        far_height_or_grade: 0,
        undecoded: (0x50, [0; 14]),
        connections: connections.iter().copied().map(ObjectNumber::new).collect(),
    }
}

fn definition(article: ArticleId, number: &str, drawing: &str, endpoint_count: u8) -> Definition {
    Definition {
        article,
        name: "Größe".to_owned(),
        article_number: number.to_owned(),
        undecoded_name: String::new(),
        undecoded_kind: [1, 70],
        undecoded_before_length: 0.0,
        track_length: 0.0,
        undecoded_after_length: 0.0,
        description: "\n".to_owned(),
        drawing: drawing.to_owned(),
        endpoint_count,
    }
}

/// 1 straight – 2 straight (sloping) – 3 turnout – 4 straight, with 5 flex track on its branch.
fn plan() -> Plan {
    let mut slope = object(STRAIGHT, (228.0, 0.0, 0.0), &[1, 3]);
    slope.far_height_or_grade = 6;
    let mut turnout = object(TURNOUT, (456.0, 0.0, 0.0), &[2, 4, 5]);
    (turnout.height, turnout.far_height_or_grade) = (6, 20);
    let mut last = object(STRAIGHT, (634.0, 0.0, 0.0), &[3, 0]);
    (last.height, last.far_height_or_grade) = (10, 10);
    last.flags = 3;
    let mut flex = object(FLEX, (630.0, 30.0, 0.25), &[3, 0]);
    (flex.height, flex.far_height_or_grade) = (9, 9);
    let mut settings = vec![0; 10];
    settings.extend(b"\x037.1\x00\x00");
    let layer = Layer {
        visible: true,
        undecoded: [0; 4],
        name: "Gebäude".to_owned(),
    };
    let text = "x".repeat(300);
    Plan {
        preview: Preview {
            width: 200,
            height: 100,
            bits: vec![0; 5000],
        },
        objects: vec![
            object(STRAIGHT, (0.0, 0.0, 0.0), &[0, 2]),
            slope,
            turnout,
            last,
            flex,
            object(LABEL, (10.0, 50.0, 0.0), &[]),
            object(TREE, (90.0, 90.0, PI), &[]),
        ],
        view_state: [1, 0, 0, 0, 1],
        layers: vec![layer; 99],
        settings,
        definitions: vec![
            definition(
                FLEX,
                "85125",
                "B30,Dp+,b,F2,0.5,0.25,100,3.00,3.00,AZDp-,b,E#\n",
                2,
            ),
            definition(LABEL, "", &format!("AS{text},-13 400 0 #0Arial,#\n"), 0),
        ],
    }
}

fn import(plan: &Plan) -> Layout {
    Layout::from_plan(plan, &ArticleShapes::learn([plan]))
}

fn endpoint(layout: &Layout, item: usize, endpoint: usize) -> Endpoint {
    layout.items[item].endpoints()[endpoint]
}

#[track_caller]
fn assert_at(endpoint: Endpoint, source: EndpointSource, (x, y, heading): (f64, f64, f64)) {
    let pose = endpoint.pose.expect("a known pose");
    let expected = Pose { x, y, heading };
    assert!(
        pose.distance(expected) < TOLERANCE,
        "{pose:?} is not at {expected:?}"
    );
    let direction_error = pose.reversed().relative(expected.reversed()).heading.abs();
    assert!(
        direction_error < TOLERANCE,
        "{pose:?} does not point like {expected:?}"
    );
    assert_eq!(endpoint.source, source, "source of the pose");
}

#[test]
fn reads_what_was_written() {
    let plan = plan();
    assert_eq!(Plan::parse(&encode(&plan)), Ok(plan.clone()));
    assert_eq!(plan.format_version().as_deref(), Some("7.1"));
}

#[test]
fn places_endpoints_of_library_articles_from_their_neighbours() {
    let layout = import(&plan());
    assert_at(
        endpoint(&layout, 0, 1),
        EndpointSource::LearntShape,
        (228.0, 0.0, 0.0),
    );
    assert_at(
        endpoint(&layout, 2, 2),
        EndpointSource::LearntShape,
        (630.0, 30.0, 0.25),
    );
    assert_at(
        endpoint(&layout, 2, 0),
        EndpointSource::Plan,
        (456.0, 0.0, f64::from(PI)),
    );
}

#[test]
fn applies_a_learnt_shape_to_open_ends() {
    let layout = import(&plan());
    assert_at(
        endpoint(&layout, 3, 1),
        EndpointSource::LearntShape,
        (862.0, 0.0, 0.0),
    );
}

#[test]
fn places_flex_track_from_its_definition_at_either_anchor() {
    let mut plan = plan();
    let far_end = endpoint(&import(&plan), 4, 1);
    let (x, y) = (630.0 + 100.0 * 0.5_f64.cos(), 30.0 + 100.0 * 0.5_f64.sin());
    assert_at(far_end, EndpointSource::Definition, (x, y, 0.75));

    plan.objects[4].anchor = 1;
    plan.objects[4].x = 717.758_26;
    plan.objects[4].y = 77.942_55;
    plan.objects[4].heading = 0.75 + PI;
    let near_end = endpoint(&import(&plan), 4, 0);
    assert_at(
        near_end,
        EndpointSource::Definition,
        (630.0, 30.0, 0.25 + f64::from(PI)),
    );
}

#[test]
fn keeps_heights_layers_and_hidden_track() {
    let layout = import(&plan());
    let assert_heights = |item: usize, expected: &[f64]| {
        let endpoints = layout.items[item].endpoints();
        assert_eq!(endpoints.len(), expected.len(), "endpoints of item {item}");
        for (endpoint, expected) in endpoints.iter().zip(expected) {
            let height = endpoint.height.expect("a known height");
            assert!(
                (height - expected).abs() < TOLERANCE,
                "item {item}: {height}, not {expected}"
            );
        }
    };
    assert_heights(1, &[0.0, 6.0]);
    // 20 per mille along the axis: 178 mm and, on the branch, 174 mm.
    assert_heights(2, &[6.0, 9.56, 9.48]);
    assert!(layout.items[3].hidden, "the hidden flag is set");
    assert!(!layout.items[2].hidden, "the hidden flag is not set");
    assert_eq!(layout.layers[0].name, "Gebäude");
}

#[test]
fn names_articles_and_reports_only_the_unknown_tree() {
    let layout = import(&plan());
    let number = |item: usize| layout.items[item].article.number.clone();
    assert_eq!(number(0), ArticleNumber::Inferred("85118".to_owned()));
    assert_eq!(number(4), ArticleNumber::Stated("85125".to_owned()));
    assert_eq!(number(6), ArticleNumber::Unknown);
    assert!(matches!(
        layout.items[5].content,
        Content::Drawing(Shape::Label { .. })
    ));
    assert_eq!(
        layout.issues,
        [Issue::UnknownLibraryObject(layout.items[6].number)]
    );
}

#[test]
fn reports_gaps_height_steps_and_one_sided_joints() {
    let mut plan = plan();
    plan.objects[4].x += 5.0;
    plan.objects[4].height = 12;
    plan.objects[1].connections[0] = None;
    let undisturbed = ArticleShapes::learn([&self::plan()]);
    let issues = Layout::from_plan(&plan, &undisturbed).issues;
    let has = |predicate: fn(&Issue) -> bool| issues.iter().any(predicate);
    assert!(
        has(|i| matches!(i, Issue::JointGap { distance, .. } if *distance > 4.9)),
        "{issues:?}"
    );
    assert!(
        has(|i| matches!(i, Issue::HeightStep { step, .. } if *step > 2.4)),
        "{issues:?}"
    );
    assert!(has(|i| matches!(i, Issue::AmbiguousJoint(_))), "{issues:?}");
}

#[test]
fn draws_every_item() {
    let svg = render_svg(&import(&plan()));
    assert_eq!(
        svg.matches(r#"class="track""#).count(),
        5,
        "three plain pieces and the two ways of the turnout"
    );
    assert_eq!(
        svg.matches(r#"class="hidden""#).count(),
        1,
        "the hidden piece"
    );
    assert_eq!(svg.matches("<circle").count(), 1, "the tree");
    assert_eq!(svg.matches("<text").count(), 1, "the label");
}

#[test]
fn rejects_every_truncated_file() {
    let bytes = encode(&plan());
    for length in 0..bytes.len() {
        assert!(
            Plan::parse(&bytes[..length]).is_err(),
            "accepted the first {length} bytes"
        );
    }
}

#[test]
fn survives_any_changed_byte() {
    let original = encode(&plan());
    for offset in 0..original.len() {
        for value in [0x00, 0x01, 0x7f, 0x80, 0xff] {
            let mut bytes = original.clone();
            bytes[offset] = value;
            if let Ok(plan) = Plan::parse(&bytes) {
                assert!(
                    !render_svg(&import(&plan)).is_empty(),
                    "offset {offset}, value {value}"
                );
            }
        }
    }
}

#[test]
fn rejects_foreign_and_oversized_files() {
    assert_eq!(
        Plan::parse(b"PK\x03\x04"),
        Err(ParseError::UnsupportedPreview)
    );
    let limit = 16 * 1024 * 1024;
    let size = limit + 1;
    assert_eq!(
        Plan::parse(&vec![0; size]),
        Err(ParseError::TooLarge { size, limit })
    );
}
