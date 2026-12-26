// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Looks through a font that anyone could have made or damaged.
//!
//! Behind [`WHOLE`], the input is the file of a font. Otherwise it is a list of changes to a bundled
//! font, each of [`CHANGE`] bytes: three for the place, the first the highest, and one for the value
//! there.

#![no_main]

use std::hint;

use libfuzzer_sys::fuzz_target;
use spwk_user_packs::api::check_font;

const FONT: &[u8] = include_bytes!("../../crates/theme/fonts/NotoSansMono-Regular.ttf");
const WHOLE: &[u8] = b"font";
const CHANGE: usize = 4;

fn changed(changes: &[u8]) -> Vec<u8> {
    let mut font = FONT.to_vec();
    for change in changes.as_chunks::<CHANGE>().0 {
        let [high, middle, low, value] = *change;
        let place = usize::from(high) << 16 | usize::from(middle) << 8 | usize::from(low);
        let place = place % font.len();
        font[place] = value;
    }
    font
}

fuzz_target!(|input: &[u8]| {
    let whole = input.strip_prefix(WHOLE).map(<[u8]>::to_vec);
    let font = whole.unwrap_or_else(|| changed(input));
    hint::black_box(check_font(font, 0));
});
