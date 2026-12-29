// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much a theme pack may hold, since it can come from anyone.

use std::time::Duration;

/// The byte limit of a complete Flieder profile.
pub const MAX_FILE_BYTES: usize = flieder_design::ThemeDocument::MAX_BYTES;

/// The largest number of themes between a theme and the end of its inheritance.
pub(crate) const MAX_BASES: usize = 8;

/// The largest number of values in a theme pack, palette entries included.
pub(crate) const MAX_VALUES: usize = 4096;

/// The longest chain of tokens that refer to one another.
pub(crate) const MAX_REFERENCE_DEPTH: usize = 8;

/// The largest length a theme can set, in device-independent pixels.
pub(crate) const MAX_LENGTH: f32 = 1000.0;

/// The longest duration a theme can set.
pub(crate) const MAX_DURATION: Duration = Duration::from_secs(10);

/// The smallest font size, in device-independent pixels (design system 04 §5).
pub(crate) const MIN_TEXT_SIZE: f32 = 12.0;
