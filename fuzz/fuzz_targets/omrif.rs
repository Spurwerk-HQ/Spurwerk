// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens an OMRIF plan that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_catalogue::api::Catalogue;
use spwk_interchange_omrif::api::OmrifImporter;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::LayoutImporter;

fuzz_target!(|file: &[u8]| {
    if let Ok(layout) = OmrifImporter.read(file) {
        assert_eq!(OmrifImporter.read(file).as_ref(), Ok(&layout));
        let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Confirmed);
        assert!(import.is_ok(), "{import:?}");
    }
});
