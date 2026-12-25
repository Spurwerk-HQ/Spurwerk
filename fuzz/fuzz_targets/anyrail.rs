// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a plan of AnyRail that anyone could have written, and reads its articles.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_catalogue::api::Catalogue;
use spwk_import_anyrail::api::AnyrailImporter;
use spwk_import_anyrail::api::AnyrailLayoutImporter;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::LayoutImporter;

fuzz_target!(|file: &[u8]| {
    let read = AnyrailImporter.read(file, "");
    assert_eq!(AnyrailImporter.read(file, ""), read);
    if let Ok(layout) = AnyrailLayoutImporter.read(file) {
        assert_eq!(AnyrailLayoutImporter.read(file).as_ref(), Ok(&layout));
        let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Confirmed);
        assert!(import.is_ok(), "{import:?}");
    }
});
