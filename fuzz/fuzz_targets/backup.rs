// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opens a backup that anyone could have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_backup::api::is_safe;

fuzz_target!(|file: &[u8]| assert!(is_safe(file)));
