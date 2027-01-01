// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a plan of AnyRail that anyone could have written, and reads its articles.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_fuzz::check_layout_importer;
use spwk_import_anyrail::api::AnyrailImporter;
use spwk_import_anyrail::api::AnyrailLayoutImporter;
use spwk_ports_interchange::api::CatalogueImporter;

fuzz_target!(|file: &[u8]| {
    let read = AnyrailImporter.read(file, "");
    assert_eq!(AnyrailImporter.read(file, ""), read);
    check_layout_importer(&AnyrailLayoutImporter, file);
});
