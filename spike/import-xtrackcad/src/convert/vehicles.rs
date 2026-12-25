// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::source::{InventoryRecord, VehicleRecord};
use crate::vehicle::{OwnedVehicle, VehicleKind, VehicleModel};

use super::frame::millimetres;

/// Turns a vehicle of the car inventory into a candidate for the Collection.
pub(super) fn owned(line: usize, record: &InventoryRecord) -> OwnedVehicle {
    let price = |amount: f64| (amount > 0.0).then_some(amount);
    let note = record.note.trim();
    OwnedVehicle {
        line,
        scale_name: record.scale.clone(),
        model: model(&record.model),
        purchase_price: price(record.purchase_price),
        value: price(record.current_price),
        condition: (record.condition > 0).then_some(record.condition),
        purchased: record.purchase_date,
        serviced: record.service_date,
        note: (!note.is_empty()).then(|| note.to_owned()),
    }
}

pub(super) fn model(record: &VehicleRecord) -> VehicleModel {
    VehicleModel {
        brand: record.manufacturer.clone(),
        prototype: record.prototype.clone(),
        name: record.description.clone(),
        number: record.part.clone(),
        railway: record.road.clone(),
        reporting_mark: record.reporting_mark.clone(),
        vehicle_number: record.number.clone(),
        kind: kind(record.kind),
        length_mm: millimetres(record.length),
        width_mm: millimetres(record.width),
        bogie_distance_mm: (record.bogie_distance > 0.0)
            .then(|| millimetres(record.bogie_distance)),
        coupled_length_mm: millimetres(record.coupled_length),
    }
}

fn kind(code: u32) -> Option<VehicleKind> {
    match code {
        10_101 => Some(VehicleKind::Diesel),
        10_201 => Some(VehicleKind::Steam),
        10_301 => Some(VehicleKind::Electric),
        30_100 => Some(VehicleKind::Freight),
        50_100 => Some(VehicleKind::Passenger),
        70_100 => Some(VehicleKind::Maintenance),
        90_100 => Some(VehicleKind::Other),
        _ => None,
    }
}
