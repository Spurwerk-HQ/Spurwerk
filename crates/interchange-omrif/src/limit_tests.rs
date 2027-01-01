// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The limits of the importer, each kept and passed by one, and the samples of its fuzz target.

use std::iter;

use serde_json::Value;
use serde_json::json;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_testkit::api::check_fuzz_seed;

use crate::api::OmrifImporter;
use crate::file::Coordinates;
use crate::file::Endpoint;
use crate::file::File;
use crate::file::Layout;
use crate::file::Section;
use crate::file::Units;
use crate::import_tests::part;
use crate::import_tests::route;
use crate::import_tests::sample;
use crate::read_layout;
use crate::way::Sheet;

/// A file with these parts and an endpoint `[x, y, direction]` for each number from 0.
fn file(endpoints: &[[u32; 3]], parts: &[Value]) -> Value {
    let endpoints = (0_u64..).zip(endpoints).map(
        |(id, [x, y, direction])| json!({ "id": id, "coord": [x, y], "direction": direction }),
    );
    let mut file = sample();
    file["layout"]["endpoints"] = endpoints.collect();
    file["layout"]["connections"] = json!([]);
    file["layout"]["parts"] = json!(parts);
    file
}

fn read(file: &Value) -> Result<ImportedLayout, ImportError> {
    OmrifImporter.read(file.to_string().as_bytes())
}

/// Endpoints in pairs that lie across from each other.
fn pairs(count: u32) -> Vec<[u32; 3]> {
    let pair = |row| [[10, row, 90], [20, row, 270]];
    (0..count).flat_map(pair).collect()
}

/// A route from the left to the right end of the pair `row` in `segments` lines.
fn across(row: u64, segments: u32) -> Value {
    let x = |segment: u32| 10.0 + 10.0 * f64::from(segment) / f64::from(segments);
    let lines = (0..segments).map(
        |segment| json!({ "type": "line", "p1": [x(segment), row], "p2": [x(segment + 1), row] }),
    );
    route(2 * row, 2 * row + 1, &lines.collect())
}

/// What becomes of the first part.
#[derive(Debug, PartialEq)]
enum Outcome {
    Ways,
    Ends,
    LeftOut(Vec<LayoutProblemKind>),
}

fn outcome(file: &Value) -> Outcome {
    let layout = read(file).unwrap();
    let kinds = layout.problems.iter().map(|problem| problem.kind.clone());
    match layout.pieces.first().map(|piece| &piece.shape) {
        Some(ImportedShape::Ways(_)) => Outcome::Ways,
        Some(ImportedShape::Ends(_) | ImportedShape::SomeEnds { .. }) => Outcome::Ends,
        None => Outcome::LeftOut(kinds.collect()),
    }
}

fn left_out() -> Outcome {
    Outcome::LeftOut(vec![LayoutProblemKind::NoScale, LayoutProblemKind::Damaged])
}

#[test]
fn a_file_has_a_limit_of_bytes() {
    let most = 32 * 1024 * 1024;
    assert_eq!(OmrifImporter.size_limit(), most);
    let read = |bytes: usize| OmrifImporter.read(&vec![b' '; bytes]);
    let most = usize::try_from(most).unwrap();
    assert_eq!(read(most), Err(ImportError::OtherKind));
    assert_eq!(read(most + 1), Err(ImportError::TooLarge));
}

#[test]
fn what_the_format_does_not_know_may_nest_as_deeply_as_it_likes() {
    const LEVELS: usize = 1_000_000;
    let (open, close) = ("[".repeat(LEVELS), "]".repeat(LEVELS));
    let file = sample().to_string();
    let file = file.replacen('{', &format!("{{\"other\":{open}{close},"), 1);
    let read = OmrifImporter.read(file.as_bytes());
    assert_eq!(read.map(|layout| layout.pieces.len()), Ok(2));
}

#[test]
fn a_part_has_a_limit_of_ends() {
    let outcome = |ends: u32| {
        let ids: Vec<_> = (0..ends).collect();
        let part = part(&json!(ids), &json!([]));
        outcome(&file(&pairs(ends.div_ceil(2)), &[part]))
    };
    assert_eq!(outcome(360), Outcome::Ends);
    assert_eq!(outcome(361), left_out());
}

#[test]
fn a_part_has_a_limit_of_routes_and_switch_points() {
    let outcome = |routes: usize, points: usize| {
        let mut part = part(
            &json!([0, 1]),
            &iter::repeat_n(across(0, 1), routes).collect(),
        );
        let point = json!({ "from": 0, "to": 1, "leg": "N" });
        part["switchpoints"] = iter::repeat_n(point, points).collect();
        outcome(&file(&pairs(1), &[part]))
    };
    assert_eq!(outcome(360, 360), Outcome::Ways);
    assert_eq!(outcome(361, 0), left_out());
    assert_eq!(outcome(1, 361), left_out());
}

/// A file with a part that has 20 positions, in each of which a leg and a way across in `segments`
/// lines are open.
fn with_positions(segments: u32) -> Value {
    // Ten ends with two legs each are too many choices, so each leg is a position.
    let mut endpoints = pairs(1);
    let mut routes = vec![across(0, segments)];
    let mut points = Vec::new();
    for turnout in 0..10_u32 {
        let y = 30 + turnout;
        let from = u64::try_from(endpoints.len()).unwrap();
        endpoints.extend([[10, y, 90], [20, y, 270], [30, y, 270]]);
        for (to, x) in [(from + 1, 20), (from + 2, 30)] {
            let line = json!([{ "type": "line", "p1": [10, y], "p2": [x, y] }]);
            routes.push(route(from, to, &line));
            points.push(json!({ "from": from, "to": to, "leg": "N" }));
        }
    }
    let ids: Vec<_> = (0..endpoints.len()).collect();
    let mut part = part(&json!(ids), &json!(routes));
    part["switchpoints"] = json!(points);
    file(&endpoints, &[part])
}

#[test]
fn the_positions_of_a_part_have_a_limit_of_curves() {
    assert_eq!(outcome(&with_positions(499)), Outcome::Ways);
    assert_eq!(outcome(&with_positions(500)), Outcome::Ends);
}

/// Reads a file whose parts have at most `curves` curves; returns the number of its pieces.
fn read_with(file: Value, curves: usize) -> Result<usize, ImportError> {
    let file: File = serde_json::from_value(file).unwrap();
    let sheet = Sheet::new(Units::Cm, 50.0).unwrap();
    read_layout::read(&file.layout, sheet, curves).map(|read| read.pieces.len())
}

#[test]
fn the_parts_of_a_file_have_a_limit_of_curves() {
    let parts = [0, 1].map(|row| part(&json!([2 * row, 2 * row + 1]), &json!([across(row, 7)])));
    let file = file(&pairs(2), &parts);
    assert_eq!(read_with(file.clone(), 14), Ok(2));
    assert_eq!(read_with(file, 13), Err(ImportError::TooLarge));
}

#[test]
fn a_part_that_has_too_many_curves_counts_with_them() {
    let file = with_positions(500);
    assert_eq!(read_with(file.clone(), 20 * 501), Ok(1));
    assert_eq!(read_with(file, 20 * 501 - 1), Err(ImportError::TooLarge));
}

#[test]
fn a_file_has_a_limit_of_entries_in_each_list() {
    let sheet = Sheet::new(Units::Cm, 50.0).unwrap();
    let read = |fill: fn(&mut Layout, usize), count: usize| {
        let mut file: File = serde_json::from_value(file(&[], &[])).unwrap();
        fill(&mut file.layout, count);
        read_layout::read(&file.layout, sheet, 0).map(drop)
    };
    let connections = |layout: &mut Layout, count| layout.connections = vec![[0, 1]; count];
    let endpoints = |layout: &mut Layout, count| {
        let endpoint = || Endpoint {
            id: 0,
            coord: Coordinates::Flat([0.0; 2]),
            direction: 0.0,
        };
        layout.endpoints = iter::repeat_with(endpoint).take(count).collect();
    };
    let sections = |layout: &mut Layout, count| {
        let section = || Section {
            id: 0,
            name: String::new(),
            length: 0.0,
        };
        layout.sections = iter::repeat_with(section).take(count).collect();
    };
    for fill in [connections, endpoints, sections] {
        assert_eq!(read(fill, 500_000), Ok(()));
        assert_eq!(read(fill, 500_001), Err(ImportError::TooLarge));
    }
}

#[test]
fn a_place_has_two_or_three_coordinates() {
    let read = |coordinates: Value| {
        let mut file = sample();
        file["layout"]["endpoints"][0]["coord"] = coordinates;
        read(&file).map(drop)
    };
    for (coordinates, expected) in [
        (json!([10]), Err(ImportError::Damaged)),
        (json!([10, 40]), Ok(())),
        (json!([10, 40, 1]), Ok(())),
        (json!([10, 40, 1, 1]), Err(ImportError::Damaged)),
    ] {
        assert_eq!(read(coordinates.clone()), expected, "{coordinates}");
    }
}
#[test]
fn a_version_is_shown_up_to_a_limit_and_without_disguise() {
    let longest = "2".repeat(20);
    for (version, shown) in [
        (longest.clone(), longest.clone()),
        (format!("{longest}2"), format!("{longest}…")),
        ("2\u{202e}1".to_owned(), "2\\u{202e}1".to_owned()),
    ] {
        let mut file = sample();
        file["version"] = json!(version);
        assert_eq!(read(&file), Err(ImportError::OtherVersion(shown)));
    }
}

#[test]
fn the_samples_of_the_fuzz_target_hold_every_kind_of_part() {
    let turnout = sample();
    let crossing = {
        let routes = json!([across(0, 1), across(1, 2)]);
        file(&pairs(2), &[part(&json!([0, 1, 2, 3]), &routes)])
    };
    let mut buffer = part(&json!([0, 1]), &json!([across(0, 1)]));
    buffer["attributes"]["type"] = json!("buffer");
    let buffer = file(&pairs(1), &[buffer]);
    let ends = file(&pairs(2), &[part(&json!([0, 1, 2]), &json!([]))]);
    for (name, file, expected) in [
        ("turnout", turnout, Outcome::Ways),
        ("crossing", crossing, Outcome::Ways),
        ("buffer", buffer, Outcome::Ways),
        ("ends", ends, Outcome::Ends),
    ] {
        assert_eq!(outcome(&file), expected, "{name}");
        let content = serde_json::to_vec_pretty(&file).unwrap();
        check_fuzz_seed("omrif", &format!("{name}.omrif"), &content).unwrap();
    }
}
