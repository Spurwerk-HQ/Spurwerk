// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens an OMRIF plan that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_fuzz::check_layout_importer;
use spwk_interchange_omrif::api::OmrifImporter;

fuzz_target!(|file: &[u8]| {
    check_layout_importer(&OmrifImporter, file);
});
