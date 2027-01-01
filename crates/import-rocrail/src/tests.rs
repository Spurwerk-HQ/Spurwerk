// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer with plans made for these tests.

use std::collections::BTreeMap;

use proptest::prelude::*;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_interchange::api::UnusedPart;
use spwk_ports_interchange::api::VehicleImporter;
use spwk_ports_interchange::api::VehicleProblemKind;
use spwk_shared_kernel::api::Length;
use spwk_testkit::api::VehicleSample;
use spwk_testkit::api::check_fuzz_seed;
use spwk_testkit::api::check_vehicle_importer;

use crate::api::RocrailImporter;

const PLAN: &str = include_str!("../tests/data/plan.xml");

fn read(file: &str) -> ImportedVehicles {
    RocrailImporter.read(file.as_bytes()).unwrap()
}

fn problems(read: &ImportedVehicles) -> Vec<(Option<usize>, VehicleProblemKind)> {
    let problems = read.problems.iter();
    problems.map(|one| (one.line, one.kind.clone())).collect()
}

#[test]
fn the_importer_keeps_the_rules_of_the_port() {
    let sample = VehicleSample {
        file: PLAN.as_bytes(),
        vehicles: 4,
        problems: &[41],
    };
    assert_eq!(check_vehicle_importer(&RocrailImporter, &[sample]), Ok(()));
}

#[test]
fn locomotives_and_cars_come_with_their_data() {
    let read = read(PLAN);
    let names: Vec<_> = read
        .vehicles
        .iter()
        .map(|one| &one.vehicle.data().name)
        .collect();
    assert_eq!(names, ["E 44", "Köf", "Donnerbüchse", "Selbstentlader"]);
    let first = &read.vehicles[0];
    let data = first.vehicle.data();
    assert_eq!(first.line, 32);
    assert_eq!(data.article_number, "4711");
    assert_eq!(data.railway_company, "DRG");
    assert_eq!(data.road_number, "E 44 007");
    assert_eq!(data.note, "Elektrolokomotive\nlaeuft & laeuft\nund laeuft");
    let length = data.dimensions.length_over_couplings;
    assert_eq!(length, Some(Length::from_millimetres(180.0)));
    assert_eq!(data.manufacturer, "");
}

#[test]
fn what_has_no_place_yet_is_counted() {
    let expected = [
        (UnusedPart::Panel, 5),
        (UnusedPart::Blocks, 2),
        (UnusedPart::Turnouts, 1),
        (UnusedPart::Signals, 1),
        (UnusedPart::Sensors, 1),
        (UnusedPart::Outputs, 1),
        (UnusedPart::Routes, 1),
        (UnusedPart::Schedules, 1),
        (UnusedPart::Actions, 2),
        (UnusedPart::Devices, 1),
        (UnusedPart::Trains, 1),
        (UnusedPart::Addresses, 2),
        (UnusedPart::Functions, 2),
        (UnusedPart::DecoderValues, 1),
        (UnusedPart::Speeds, 1),
        (UnusedPart::Pictures, 1),
        (UnusedPart::VehicleData, 3),
    ];
    assert_eq!(read(PLAN).unused, BTreeMap::from(expected));
}

#[test]
fn speeds_of_the_prototype_count_as_speeds() {
    let read = read(r#"<plan><lclist><lc id="A" Vmaxkmh="90" Vminkmh="0"/></lclist></plan>"#);
    assert_eq!(read.unused, BTreeMap::from([(UnusedPart::Speeds, 1)]));
}

#[test]
fn a_length_that_no_model_has_is_told_and_left_out() {
    let read = read(r#"<plan><lclist><lc id="A" len="22"/><lc id="B" len="0"/></lclist></plan>"#);
    let length = Length::from_millimetres(22.0);
    let expected = vec![(Some(1), VehicleProblemKind::OddLength(length))];
    assert_eq!(problems(&read), expected);
    let mut data = read.vehicles.iter().map(|one| one.vehicle.data());
    assert!(data.all(|data| data.dimensions.length_over_couplings.is_none()));
}

#[test]
fn the_scale_of_the_plan_tells_whether_a_length_can_be_right() {
    let length = |scale: &str| {
        let plan = format!(r#"<plan {scale}><carlist><car id="A" len="28"/></carlist></plan>"#);
        let read = read(&plan);
        let data = read.vehicles[0].vehicle.data();
        data.dimensions.length_over_couplings
    };
    for coach_in_centimetres in ["", r#"scale="87.1""#, r#"scale="0""#, r#"scale="x""#] {
        assert_eq!(length(coach_in_centimetres), None, "{coach_in_centimetres}");
    }
    let small_locomotive = Some(Length::from_millimetres(28.0));
    assert_eq!(length(r#"scale="220""#), small_locomotive);
}

#[test]
fn a_vehicle_without_a_name_is_told_and_left_out() {
    let read = read("<plan><lclist><lc addr=\"3\"/>\n<lc id=\" \"/></lclist></plan>");
    let kinds = [
        (Some(1), VehicleProblemKind::Unusable),
        (Some(2), VehicleProblemKind::Unusable),
        (None, VehicleProblemKind::NoVehicles),
    ];
    assert_eq!(problems(&read), kinds);
}

#[test]
fn a_file_that_breaks_off_keeps_its_vehicles() {
    let read = read("<plan><lclist><lc id=\"A\"/>\n<lc id=\"B");
    assert_eq!(read.vehicles.len(), 1);
    assert_eq!(problems(&read), [(Some(2), VehicleProblemKind::CutOff)]);
}

#[test]
fn a_layout_of_modules_names_its_files() {
    let read = read("<modplan><module title=\"A\"/><module title=\"B\"/></modplan>");
    assert_eq!(read.unused, BTreeMap::from([(UnusedPart::Modules, 2)]));
    assert_eq!(problems(&read), [(None, VehicleProblemKind::NoVehicles)]);
}

#[test]
fn files_of_other_kinds_are_refused() {
    for file in ["", "text", "<html></html>", "<rocrail/>", "<plan", "{}"] {
        let read = RocrailImporter.read(file.as_bytes());
        assert_eq!(read, Err(ImportError::OtherKind), "{file}");
    }
}

#[test]
fn old_files_in_latin_1_are_read() {
    let read = RocrailImporter.read(b"<plan><carlist><car id=\"K\xFChlwagen\"/></carlist></plan>");
    assert_eq!(read.unwrap().vehicles[0].vehicle.data().name, "Kühlwagen");
}

#[test]
fn a_file_has_a_limit_of_bytes() {
    let most = 64 * 1024 * 1024;
    assert_eq!(RocrailImporter.size_limit(), most);
    let longer = vec![b' '; usize::try_from(most + 1).unwrap()];
    assert_eq!(RocrailImporter.read(&longer), Err(ImportError::TooLarge));
}

#[test]
fn a_plan_has_a_limit_of_vehicles() {
    let read = |count: usize| {
        let read = read(&format!("<plan>{}</plan>", "<lc id=\"A\"/>".repeat(count)));
        assert_eq!(problems(&read), []);
        (read.vehicles.len(), read.unused)
    };
    assert_eq!(read(10_000), (10_000, BTreeMap::new()));
    let more = BTreeMap::from([(UnusedPart::MoreVehicles, 2)]);
    assert_eq!(read(10_002), (10_000, more));
}

#[test]
fn an_ampersand_that_begins_no_reference_stays() {
    let file = "<plan><lclist><lc id=\"A\" desc=\"&&&&&#0000000228;&&uuml;&\"/></lclist></plan>\n";
    let read = read(file);
    let note = &read.vehicles[0].vehicle.data().note;
    assert_eq!(note, "&&&&&#0000000228;&ü&");
    check_fuzz_seed("rocrail-plan", "ampersands.xml", file.as_bytes()).unwrap();
}

#[test]
fn unknown_elements_are_told_once_and_not_without_end() {
    let twice = read("<plan><dragon/>\n<dragon/></plan>");
    let dragon = VehicleProblemKind::UnknownKind("dragon".to_owned());
    let expected = [(Some(1), dragon), (None, VehicleProblemKind::NoVehicles)];
    assert_eq!(problems(&twice), expected);
    let disguised = read("<plan><dra\u{202e}gon/></plan>");
    let shown = VehicleProblemKind::UnknownKind("dra\\u{202e}gon".to_owned());
    let expected = [(Some(1), shown), (None, VehicleProblemKind::NoVehicles)];
    assert_eq!(problems(&disguised), expected);
    for (length, told) in [(100, 2), (101, 1)] {
        let long = format!("<plan><{}/></plan>", "x".repeat(length));
        assert_eq!(problems(&read(&long)).len(), told, "{length}");
    }
    let many: Vec<_> = (0..100).map(|number| format!("<x{number}/>")).collect();
    let many = format!("<plan>{}</plan>", many.concat());
    assert_eq!(problems(&read(&many)).len(), 21);
}

proptest! {
    #[test]
    fn a_changed_file_is_read_or_refused(
        at in 0_usize..PLAN.len(),
        put in prop_oneof![Just(b'<'), Just(b'"'), Just(b'&'), Just(b'>'), Just(b'/'), Just(0xFF)],
    ) {
        let mut file = PLAN.as_bytes().to_vec();
        file[at] = put;
        if let Ok(read) = RocrailImporter.read(&file) {
            prop_assert!(read.vehicles.len() <= 4);
        }
    }
}
