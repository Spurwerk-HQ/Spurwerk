// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a plan of WinTrack that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_fuzz::check_layout_importer;
use spwk_import_wintrack::api::WintrackImporter;

fuzz_target!(|file: &[u8]| {
    check_layout_importer(&WintrackImporter, file);
});
