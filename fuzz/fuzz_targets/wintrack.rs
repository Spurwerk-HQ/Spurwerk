// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a plan of WinTrack that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_catalogue::api::Catalogue;
use spwk_import_wintrack::api::WintrackImporter;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::LayoutImporter;

fuzz_target!(|file: &[u8]| {
    if let Ok(layout) = WintrackImporter.read(file) {
        assert_eq!(WintrackImporter.read(file).as_ref(), Ok(&layout));
        let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Confirmed);
        assert!(import.is_ok(), "{import:?}");
    }
});
