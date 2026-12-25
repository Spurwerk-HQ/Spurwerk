// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a parameter file of XTrackCAD that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_import_xtrackcad::api::XtrackcadImporter;
use spwk_ports_interchange::api::CatalogueImporter;

fuzz_target!(|file: &[u8]| {
    if let Ok(read) = XtrackcadImporter.read(file, "") {
        assert_eq!(XtrackcadImporter.read(file, ""), Ok(read));
    }
});
