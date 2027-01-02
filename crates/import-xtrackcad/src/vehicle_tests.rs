// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The vehicles of a layout.

use std::collections::BTreeMap;

use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_rolling_stock::api::VehicleData;

use crate::api::XtrackcadLayoutImporter;

const VERSION_10: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-10.xtc");
const VERSION_12: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-12.xtc");

fn read(file: &str) -> ImportedLayout {
    XtrackcadLayoutImporter.read(file.as_bytes()).unwrap()
}

/// A layout with one vehicle that has this title and these numbers behind it.
fn with_vehicle(title: &str, numbers: &str) -> ImportedLayout {
    read(&format!(
        "VERSION 10\nSCALE HO\nCAR 1 HO \"{title}\" {numbers}\nEND\n"
    ))
}

fn vehicles(layout: &ImportedLayout) -> Vec<&VehicleData> {
    let vehicles = layout.vehicles.iter();
    vehicles.map(|one| one.vehicle.data()).collect()
}

/// The lengths over buffers and couplings, the width and the distance of the bogies in inches.
fn inches(data: &VehicleData) -> [Option<f64>; 4] {
    let sizes = data.dimensions;
    let sizes = [
        sizes.length_over_buffers,
        sizes.length_over_couplings,
        sizes.width,
        sizes.bogie_distance,
    ];
    sizes.map(|size| size.map(|size| (size.inches() * 1000.0).round() / 1000.0))
}

#[test]
fn a_vehicle_keeps_what_tells_it_from_others() {
    let layout = read(VERSION_10);
    let [first, second] = vehicles(&layout)[..] else {
        panic!("{:?}", layout.vehicles);
    };
    let texts = [
        &first.manufacturer,
        &first.name,
        &first.article_number,
        &first.railway_company,
        &first.road_number,
    ];
    assert_eq!(
        texts,
        ["Maker", "Wagon Green", "W-1", "Railway", "RW 12 34"]
    );
    assert_eq!([&*second.name, &*second.road_number], ["Wagon", ""]);
    let lines: Vec<_> = layout.vehicles.iter().map(|one| one.line).collect();
    assert_eq!(lines, [49, 50]);
}

#[test]
fn the_texts_of_a_vehicle_are_shown_as_they_are_written() {
    for (file, texts) in [
        (VERSION_10, ["Maker", "Wagon", "Really a"]),
        (VERSION_12, ["Maker", "Engine", "Runs"]),
    ] {
        for text in texts {
            let (first, rest) = text.split_at(2);
            let disguised = file.replace(text, &format!("{first}\u{202e}{rest}"));
            assert_ne!(disguised, file);
            assert_eq!(read(&disguised).vehicles, read(file).vehicles, "{text}");
        }
    }
}

#[test]
fn a_vehicle_keeps_its_sizes() {
    let expected = [Some(6.45), Some(6.85), Some(0.75), Some(5.713)];
    assert_eq!(inches(vehicles(&read(VERSION_10))[0]), expected);
    let without_bogies = [Some(6.45), Some(6.85), Some(0.75), None];
    assert_eq!(inches(vehicles(&read(VERSION_12))[0]), without_bogies);
}

#[test]
fn a_vehicle_keeps_its_note_in_every_version() {
    let old = read(VERSION_10);
    let expected = "Really a W-3\nSTRAIGHT from the shop";
    assert_eq!(vehicles(&old)[1].note, expected);
    assert_eq!(vehicles(&read(VERSION_12))[0].note, "Runs\nwell");
}

#[test]
fn the_options_of_an_old_vehicle_tell_whether_a_note_follows() {
    let car = "CAR 1 HO \"Maker\tWagon\"";
    let behind = "1 5 1 0 0 3 6 0";
    let layout = read(&format!(
        "VERSION 10\nSCALE HO\n{car} 256 {behind}\nTITLE1 IN CAPITALS\n    END\n\
         {car} 768 {behind}\nTITLE1 AGAIN\n    END\n\tE 1 0 90\n\tEND\n{car} 0 {behind}\n\
         TITLE1 Yard\nEND\n"
    ));
    assert_eq!(layout.problems, []);
    let notes: Vec<_> = vehicles(&layout)
        .into_iter()
        .map(|one| &*one.note)
        .collect();
    assert_eq!(notes, ["TITLE1 IN CAPITALS", "TITLE1 AGAIN", ""]);
    assert_eq!(layout.title, "Yard");
}

#[test]
fn a_description_that_names_the_prototype_is_the_whole_name() {
    let layout = with_vehicle("Maker\tClass 4\tLoco Class 4\t1\t\t\t", "2 1 5 1 0 0 3 6 0");
    assert_eq!(vehicles(&layout)[0].name, "Loco Class 4");
}

#[test]
fn what_a_vehicle_cost_is_counted_as_left_out() {
    let layout = read(VERSION_10);
    assert_eq!(layout.left_out[&LeftOut::VehicleValues], 1);
    let without = with_vehicle("Maker\tWagon", "2 1 5 1 0 0 3 6 0 0.000 0.000 0 0 0");
    assert_eq!(without.left_out.get(&LeftOut::VehicleValues), None);
}

#[test]
fn a_layout_has_a_limit_of_vehicles() {
    let car = "CAR 1 HO \"Maker\tWagon\" 2 1 5 1 0 0 3 6 0\n";
    let read = |count: usize| {
        let layout = read(&format!("VERSION 10\nSCALE HO\n{}END\n", car.repeat(count)));
        assert_eq!(layout.problems, []);
        (layout.vehicles.len(), layout.left_out)
    };
    assert_eq!(read(10_000), (10_000, BTreeMap::new()));
    let more = BTreeMap::from([(LeftOut::MoreVehicles, 2)]);
    assert_eq!(read(10_002), (10_000, more));
}

#[test]
fn a_vehicle_that_nothing_names_or_measures_is_told() {
    let damaged = |layout: ImportedLayout| {
        assert_eq!(layout.vehicles, []);
        let problems = layout.problems.iter();
        let problems = problems.map(|problem| (problem.line, problem.kind.clone()));
        problems.collect::<Vec<_>>()
    };
    let expected = [(Some(3), LayoutProblemKind::Damaged)];
    assert_eq!(
        damaged(with_vehicle("\t\t\t\t\t\t", "2 1 5 1 0 0 3 6 0")),
        expected
    );
    assert_eq!(damaged(with_vehicle("Maker\tWagon", "2 1 5")), expected);
}
