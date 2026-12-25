// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a layout of XTrackCAD that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_catalogue::api::Catalogue;
use spwk_import_xtrackcad::api::XtrackcadLayoutImporter;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::LayoutImporter;

fuzz_target!(|file: &[u8]| {
    if let Ok(layout) = XtrackcadLayoutImporter.read(file) {
        assert_eq!(XtrackcadLayoutImporter.read(file).as_ref(), Ok(&layout));
        let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
        assert!(import.is_ok(), "{import:?}");
    }
});
