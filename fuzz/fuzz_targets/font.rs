// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Looks through a font that anyone could have damaged.
//!
//! The input is a list of changes to a bundled font, each of [`CHANGE`] bytes: three for the place,
//! the first the highest, and one for the value there.

#![no_main]

use std::hint;

use libfuzzer_sys::fuzz_target;
use spwk_user_packs::api::check_font;

const FONT: &[u8] = include_bytes!("../../crates/theme/fonts/NotoSansMono-Regular.ttf");
const CHANGE: usize = 4;

fuzz_target!(|changes: &[u8]| {
    let mut font = FONT.to_vec();
    for change in changes.as_chunks::<CHANGE>().0 {
        let [high, middle, low, value] = *change;
        let place = usize::from(high) << 16 | usize::from(middle) << 8 | usize::from(low);
        let place = place % font.len();
        font[place] = value;
    }
    hint::black_box(check_font(font, 0));
});
