// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a layout of XTrackCAD that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_fuzz::check_layout_importer;
use spwk_import_xtrackcad::api::XtrackcadLayoutImporter;

fuzz_target!(|file: &[u8]| {
    check_layout_importer(&XtrackcadLayoutImporter, file);
});
