// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a data set of the Catalogue that anyone could have written and writes it again.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_store_catalogue::api::survives_writing;

fuzz_target!(|json: &[u8]| assert!(survives_writing(json)));
