// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use super::*;

fn named(name: &str) -> VehicleData {
    VehicleData {
        name: name.to_owned(),
        ..VehicleData::default()
    }
}

fn long(value: f64) -> VehicleData {
    let length = Some(Length::from_millimetres(value));
    VehicleData {
        dimensions: Dimensions {
            length_over_couplings: length,
            ..Dimensions::default()
        },
        ..named("Tank wagon")
    }
}

#[test]
fn a_vehicle_keeps_what_is_known_of_it() {
    let data = VehicleData {
        manufacturer: "Example Models".to_owned(),
        article_number: "4711".to_owned(),
        railway_company: "Example Railway".to_owned(),
        road_number: "80 123-4".to_owned(),
        note: "First line\nSecond line\twith a tab".to_owned(),
        ..long(120.5)
    };
    let vehicle = Vehicle::new(ObjectId::FIRST, NewVehicle::new(data.clone()).unwrap());
    assert_eq!(vehicle.id(), ObjectId::FIRST);
    assert_eq!(vehicle.data(), &data);
}

#[test]
fn spaces_around_texts_are_left_out() {
    let data = VehicleData {
        note: " Bought used \n".to_owned(),
        ..named("  Tank wagon ")
    };
    let vehicle = NewVehicle::new(data).unwrap();
    assert_eq!(vehicle.data().name, "Tank wagon");
    assert_eq!(vehicle.data().note, "Bought used");
}

#[test]
fn a_vehicle_needs_something_that_tells_it_from_others() {
    let only_a_note = VehicleData {
        note: "Blue".to_owned(),
        ..named("  ")
    };
    assert_eq!(NewVehicle::new(only_a_note), Err(VehicleError::Unnamed));
    let only_a_number = VehicleData {
        road_number: "80 123-4".to_owned(),
        ..VehicleData::default()
    };
    assert!(NewVehicle::new(only_a_number).is_ok());
}

#[test]
fn texts_have_a_greatest_length() {
    assert!(NewVehicle::new(named(&"ü".repeat(200))).is_ok());
    let too_long = NewVehicle::new(named(&"ü".repeat(201)));
    assert_eq!(too_long, Err(VehicleError::Text));
    let note = |length| VehicleData {
        note: "ü".repeat(length),
        ..named("Tank wagon")
    };
    assert!(NewVehicle::new(note(10_000)).is_ok());
    assert_eq!(NewVehicle::new(note(10_001)), Err(VehicleError::Note));
}

#[test]
fn a_text_other_than_the_note_has_one_line() {
    for name in ["Tank\nwagon", "Tank\u{202e}wagon"] {
        let vehicle = NewVehicle::new(named(name));
        assert_eq!(vehicle, Err(VehicleError::Text), "{name:?}");
    }
    let note = |note: &str| VehicleData {
        note: note.to_owned(),
        ..named("Tank wagon")
    };
    assert!(NewVehicle::new(note("one\n\ttwo")).is_ok());
    for text in ["\u{7}bell", "\u{202e}lleb"] {
        assert_eq!(NewVehicle::new(note(text)), Err(VehicleError::Note));
    }
}

#[test]
fn sizes_are_those_of_a_model() {
    for value in [0.1, 120.0, 10_000.0] {
        assert!(NewVehicle::new(long(value)).is_ok(), "{value}");
    }
    for value in [0.0, -1.0, 10_000.1, f64::NAN, f64::INFINITY] {
        let refused = NewVehicle::new(long(value));
        assert_eq!(refused, Err(VehicleError::Size), "{value}");
    }
}
