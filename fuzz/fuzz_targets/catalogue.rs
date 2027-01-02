// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a data set of the Catalogue that anyone could have written, writes it again and makes a
//! Catalogue of it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_store_catalogue::api::can_be_planned_with;
use spwk_store_catalogue::api::survives_writing;

fuzz_target!(|json: &[u8]| {
    assert!(survives_writing(json));
    assert!(can_be_planned_with(json));
});
