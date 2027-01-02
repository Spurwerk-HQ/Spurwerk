// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The timber of a piece of benchwork.

use spwk_shared_kernel::api::Length;
use spwk_track::api::Laid;
use spwk_track::api::Profile;
use spwk_track::api::Timber;

/// Where the parts of the number begin, and how many bits the sizes have.
const PROFILE: u32 = 24;
const WIDTH: u32 = 17;
const WIDTH_BITS: i64 = 0x7F;
const HEIGHT: u32 = 9;
const HEIGHT_BITS: i64 = 0xFF;
const LAID_BITS: i64 = 0b111;

/// The timber with this number, which holds the profile, the width and height in inches and the
/// side that it lies on; `None` if a part has no meaning.
pub(super) fn timber(number: i64) -> Option<Timber> {
    let inches = |from: u32, bits: i64| {
        let size = u8::try_from((number >> from) & bits).ok();
        size.filter(|size| *size > 0)
            .map(|size| Length::from_inches(f64::from(size)))
    };
    Some(Timber {
        profile: match number >> PROFILE {
            0 => Profile::Rectangular,
            1 => Profile::LGirder,
            2 => Profile::TGirder,
            _ => return None,
        },
        width: inches(WIDTH, WIDTH_BITS)?,
        height: inches(HEIGHT, HEIGHT_BITS)?,
        laid: match number & LAID_BITS {
            0 => Laid::OnEdge,
            1 => Laid::Flat,
            _ => return None,
        },
    })
}
