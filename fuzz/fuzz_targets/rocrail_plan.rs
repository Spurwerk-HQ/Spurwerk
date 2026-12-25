// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the vehicles in a plan of Rocrail that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_import_rocrail::api::RocrailImporter;
use spwk_ports_interchange::api::VehicleImporter;

fuzz_target!(|file: &[u8]| {
    if let Ok(read) = RocrailImporter.read(file) {
        assert_eq!(RocrailImporter.read(file), Ok(read));
    }
});
