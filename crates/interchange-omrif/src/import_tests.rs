// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use glam::DVec2;
use proptest::prelude::*;
use serde_json::Value;
use serde_json::json;
use spwk_catalogue::api::Catalogue;
use spwk_geometry::api::Pose;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_testkit::api::LayoutSample;
use spwk_testkit::api::check_layout_importer;
use spwk_track::api::Cover;
use spwk_track::api::Insulation;
use spwk_track::api::Support;

use crate::api::OmrifImporter;

pub(crate) fn part(ends: &Value, routes: &Value) -> Value {
    json!({
        "attributes": { "id": 1, "type": "unknown", "bridge": false, "hidden": false },
        "drawing": null,
        "endpoint-ids": ends,
        "routes": routes,
    })
}

pub(crate) fn route(from: u64, to: u64, segments: &Value) -> Value {
    json!({
        "from": from, "to": to, "length": 10, "direction-of-travel": "both", "route": segments,
    })
}

/// In centimetres on a sheet of 100 by 50: a straight from 10 to 20 at y 40, joined to a turnout
/// that leads on to 30 and to the left by a quarter turn of the radius 10.
pub(crate) fn sample() -> Value {
    let straight = part(
        &json!([0, 1]),
        &json!([route(
            0,
            1,
            &json!([{ "type": "line", "p1": [10, 40], "p2": [20, 40] }])
        )]),
    );
    let through = json!([{ "type": "line", "p1": [20.01, 40], "p2": [30, 40.02] }]);
    let branch = json!([{
        "type": "arc", "p1": [20.01, 40], "p2": [30, 30], "angle": -90, "direction": 270,
        "radius": 10, "center": [20, 30],
    }]);
    let mut turnout = part(
        &json!([2, 3, 4]),
        &json!([route(2, 3, &through), route(2, 4, &branch)]),
    );
    turnout["switchpoints"] = json!([
        { "from": 2, "to": 3, "leg": "N" }, { "from": 2, "to": 4, "leg": "L" },
    ]);
    json!({
        "version": "1.0",
        "layout": {
            "attributes": { "units": "cm", "length": 100, "width": 50 },
            "connections": [[1, 2]],
            "endpoints": [
                { "id": 0, "coord": [10, 40], "direction": 90 },
                { "id": 1, "coord": [20, 40], "direction": 270 },
                { "id": 2, "coord": [20, 40], "direction": 90 },
                { "id": 3, "coord": [30, 40], "direction": 270 },
                { "id": 4, "coord": [30, 30], "direction": 0 },
            ],
            "parts": [straight, turnout],
            "sections": [],
        },
    })
}

fn read(file: &Value) -> ImportedLayout {
    OmrifImporter.read(file.to_string().as_bytes()).unwrap()
}

fn kinds(layout: &ImportedLayout) -> Vec<LayoutProblemKind> {
    let problems = layout.problems.iter();
    problems.map(|problem| problem.kind.clone()).collect()
}

#[track_caller]
fn assert_at(end: Pose, x: f64, y: f64, degrees: f64) {
    let gap = end.position.distance(DVec2::new(x, y));
    let kink = (end.direction - Angle::from_degrees(degrees)).normalised();
    assert!(gap < 1e-6 && kink.radians().abs() < 1e-6, "{end:?}");
}

#[test]
fn the_importer_keeps_the_rules_of_its_port() {
    let file = sample().to_string();
    let sample = LayoutSample {
        file: file.as_bytes(),
        pieces: 2,
        joints: 1,
        drawings: 0,
        problems: &[],
    };
    check_layout_importer(&OmrifImporter, &[sample]).unwrap();
}

#[test]
fn places_count_upwards_and_directions_from_the_right() {
    let layout = read(&sample());
    let [straight, turnout] = layout.pieces.as_slice() else {
        panic!("{layout:?}");
    };
    let ends = straight.shape.ends();
    assert_at(ends[0], 100.0, 100.0, 180.0);
    assert_at(ends[1], 200.0, 100.0, 0.0);
    assert_at(turnout.shape.ends()[2], 300.0, 200.0, 90.0);
    assert_eq!(kinds(&layout), [LayoutProblemKind::NoScale]);
}

#[test]
fn the_legs_of_a_turnout_are_its_positions() {
    let layout = read(&sample());
    let ImportedShape::Ways(turnout) = &layout.pieces[1].shape else {
        panic!("{layout:?}");
    };
    let positions = turnout.positions();
    let names: Vec<_> = positions.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["N", "L"]);
    let branch = &positions[1].routes[0];
    let quarter = std::f64::consts::FRAC_PI_2 * 100.0;
    assert!((branch.length().millimetres() - quarter).abs() < 0.2);
    assert_eq!(branch.from().map(|end| end.0), Some(0));
    assert_eq!(branch.to().map(|end| end.0), Some(2));
    let middle = branch.curves()[0].pose_at(Length::from_millimetres(quarter / 2.0));
    let expected =
        DVec2::new(200.0, 200.0) + DVec2::from_angle(-std::f64::consts::FRAC_PI_4) * 100.0;
    assert!(middle.position.distance(expected) < 0.2, "{middle:?}");
}

#[test]
fn an_arc_of_more_than_half_a_circle_keeps_its_length() {
    let mut file = sample();
    file["layout"]["parts"][1]["routes"][1]["route"][0] = json!({
        "type": "arc", "p1": [20, 40], "p2": [30, 30], "angle": 270, "direction": 90,
        "radius": 10, "center": [20, 30],
    });
    let layout = read(&file);
    let ImportedShape::Ways(turnout) = &layout.pieces[1].shape else {
        panic!("{layout:?}");
    };
    let length = turnout.positions()[1].routes[0].length().millimetres();
    assert!((length - 1.5 * std::f64::consts::PI * 100.0).abs() < 0.1);
}

#[test]
fn a_part_tells_its_bed_its_label_and_its_heights() {
    let mut file = sample();
    let attributes = &mut file["layout"]["parts"][0]["attributes"];
    attributes["bridge"] = json!(true);
    attributes["hidden"] = json!(true);
    attributes["label"] = json!(" Siding ");
    file["layout"]["endpoints"][1]["coord"] = json!([20, 40, 7.5]);
    let layout = read(&file);
    let straight = &layout.pieces[0];
    assert_eq!(straight.bed.cover, Cover::Hidden);
    assert_eq!(straight.bed.support, Support::Bridge);
    assert_eq!(straight.label.as_ref().unwrap().name, "Siding");
    let height = Length::from_millimetres(75.0);
    let expected = BTreeMap::from([(0, Length::ZERO), (1, height)]);
    assert_eq!(straight.heights, expected);
    assert!(read(&sample()).pieces[0].heights.is_empty());
}

#[test]
fn a_height_that_makes_no_sense_is_left_out() {
    let mut file = sample();
    file["layout"]["endpoints"][1]["coord"] = json!([20, 40, 1e9]);
    let straight = &read(&file).pieces[0];
    assert_eq!(straight.heights, BTreeMap::from([(0, Length::ZERO)]));
}

#[test]
fn the_track_in_a_buffer_stop_has_one_end() {
    let mut file = sample();
    file["layout"]["parts"][0]["attributes"]["type"] = json!("buffer");
    let buffer = read(&file).pieces[0].shape.clone();
    let ImportedShape::Ways(buffer) = buffer else {
        panic!("{buffer:?}");
    };
    // The end at 20, which the turnout joins.
    assert_eq!(buffer.endpoints().len(), 1);
    assert_at(buffer.endpoints()[0], 200.0, 100.0, 0.0);
    let way = &buffer.positions()[0].routes[0];
    assert_eq!((way.from(), way.to().map(|end| end.0)), (None, Some(0)));

    file["layout"]["connections"] = json!([]);
    assert_at(read(&file).pieces[0].shape.ends()[0], 100.0, 100.0, 180.0);
}

#[test]
fn a_section_is_insulated_from_all_other_track() {
    let mut file = sample();
    file["layout"]["sections"] = json!([
        { "id": 1, "name": "A", "length": 1 }, { "id": 2, "name": "B", "length": 1 },
    ]);
    assert_eq!(read(&file).joints[0].insulation, Insulation::None);
    file["layout"]["parts"][0]["routes"][0]["section"] = json!(1);
    assert_eq!(read(&file).joints[0].insulation, Insulation::Both);
    file["layout"]["parts"][1]["routes"][0]["section"] = json!(1);
    assert_eq!(read(&file).joints[0].insulation, Insulation::None);
    file["layout"]["parts"][1]["routes"][0]["section"] = json!(2);
    let layout = read(&file);
    assert_eq!(layout.joints[0].insulation, Insulation::Both);
    assert_eq!(layout.left_out, BTreeMap::from([(LeftOut::Controls, 2)]));
}

#[test]
fn what_does_not_fit_is_reported_and_the_rest_is_kept() {
    let mut file = sample();
    file["layout"]["parts"][1]["routes"][0]["route"][0]["p2"] = json!([35, 40]);
    file["layout"]["connections"] = json!([[1, 2], [2, 1], [0, 99]]);
    let mut twice = file["layout"]["parts"][0].clone();
    twice["endpoint-ids"] = json!([0, 1]);
    file["layout"]["parts"].as_array_mut().unwrap().push(twice);
    let layout = read(&file);
    let expected = [
        LayoutProblemKind::NoScale,
        LayoutProblemKind::BrokenWays,
        LayoutProblemKind::Damaged,
        LayoutProblemKind::Damaged,
        LayoutProblemKind::LooseEnd,
    ];
    assert_eq!(kinds(&layout), expected);
    assert_eq!(layout.pieces.len(), 2);
    assert_eq!(layout.joints.len(), 1);
    assert!(matches!(layout.pieces[1].shape, ImportedShape::Ends(_)));
}

#[test]
fn other_files_and_versions_are_refused() {
    let read = |file: &str| OmrifImporter.read(file.as_bytes()).err();
    assert_eq!(read("{}"), Some(ImportError::OtherKind));
    assert_eq!(read("not JSON"), Some(ImportError::OtherKind));
    let damaged = r#"{ "layout": { "parts": 3 } }"#;
    assert_eq!(read(damaged), Some(ImportError::Damaged));
    let mut file = sample();
    file["version"] = json!("2.0");
    let version = Some(ImportError::OtherVersion("2.0".to_owned()));
    assert_eq!(read(&file.to_string()), version);
    let marked = format!("\u{feff}{}", sample());
    assert_eq!(read(&marked), None);
}

proptest! {
    #[test]
    fn a_changed_file_makes_a_project_or_is_refused(
        nth in 0_usize..2_000,
        number in prop_oneof![Just("0"), Just("-1"), Just("1e9"), Just("1e400"), Just("3")],
    ) {
        let file = sample().to_string();
        let digits: Vec<_> = file.match_indices(|letter: char| letter.is_ascii_digit()).collect();
        let (at, digit) = digits[nth % digits.len()];
        let (before, after) = file.split_at(at);
        let changed = format!("{before}{number}{}", after.strip_prefix(digit).unwrap());
        if let Ok(layout) = OmrifImporter.read(changed.as_bytes()) {
            let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Confirmed);
            prop_assert!(import.is_ok(), "{import:?}");
        }
    }
}

#[test]
fn a_part_whose_ends_lie_too_far_apart_is_left_out() {
    const FAR_ENDS: &[u8] = include_bytes!("../../../fuzz/corpus/omrif/far-ends.omrif");
    let layout = OmrifImporter.read(FAR_ENDS).unwrap();
    let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
    assert_eq!(import.unwrap().unshaped(), [1]);
}
