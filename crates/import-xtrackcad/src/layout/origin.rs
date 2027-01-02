// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where the parts of an object stand.

use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Angle;

use crate::format_version::FormatVersion;
use crate::track_body;
use crate::words::Words;

/// Reads `x y [height] angle`.
pub(super) fn origin(words: &mut Words<'_>, version: FormatVersion) -> Option<Placement> {
    let place = track_body::point_of(words, version.has_heights())?;
    let clockwise = words.number()?;
    Some(Placement::new(place, Angle::from_degrees(-clockwise)))
}
