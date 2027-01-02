// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Collections that use everything the format can hold. Their vehicles are invented.

use spwk_collection::api::Collection;
use spwk_rolling_stock::api::Dimensions;
use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::Vehicle;
use spwk_rolling_stock::api::VehicleData;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

/// Every sample with its name.
pub(crate) fn all() -> [(&'static str, Collection); 2] {
    [
        ("empty", Collection::default()),
        ("several-vehicles", several_vehicles()),
    ]
}

fn several_vehicles() -> Collection {
    let size = |millimetres| Some(Length::from_millimetres(millimetres));
    let tank_wagon = VehicleData {
        manufacturer: "Example Models".to_owned(),
        article_number: "4711".to_owned(),
        name: "Tank wagon".to_owned(),
        railway_company: "Example Railway".to_owned(),
        road_number: "80 123-4".to_owned(),
        dimensions: Dimensions {
            length_over_buffers: size(142.5),
            length_over_couplings: size(145.0),
            width: size(34.0),
            bogie_distance: size(82.75),
        },
        note: "Bought used.\nOne buffer is missing.".to_owned(),
    };
    let shunter = VehicleData {
        road_number: "D 7".to_owned(),
        ..VehicleData::default()
    };
    let vehicles = [(1, tank_wagon), (3, shunter)].map(|(id, data)| {
        let vehicle = NewVehicle::new(data).unwrap();
        Vehicle::new(ObjectId::new(id).unwrap(), vehicle)
    });
    // The vehicles 2 and 4 are gone.
    Collection::new(vehicles, ObjectId::new(4)).unwrap()
}
