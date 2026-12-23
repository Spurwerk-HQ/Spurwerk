// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The bundled font files (design system 04 §1 and §2).
//!
//! The files in `fonts/` are unchanged from their release, with their licence in `OFL.txt`.

use crate::value::Typeface;
use crate::value::Weight;

/// The TrueType file of a bundled face in one weight.
#[must_use]
pub const fn font_file(face: Typeface, weight: Weight) -> &'static [u8] {
    match (face, weight) {
        (Typeface::Sans, Weight::Regular) => include_bytes!("../fonts/NotoSans-Regular.ttf"),
        (Typeface::Sans, Weight::SemiBold) => include_bytes!("../fonts/NotoSans-SemiBold.ttf"),
        (Typeface::Mono, Weight::Regular) => include_bytes!("../fonts/NotoSansMono-Regular.ttf"),
        (Typeface::Mono, Weight::SemiBold) => include_bytes!("../fonts/NotoSansMono-SemiBold.ttf"),
    }
}
