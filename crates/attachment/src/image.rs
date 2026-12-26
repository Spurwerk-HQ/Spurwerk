// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What is known of an image without decoding it.

use crate::attachment::AttachmentError;
use crate::orientation::Orientation;

/// The size of an image and the way it is to be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageInfo {
    /// The number of columns as stored.
    pub width: u32,
    /// The number of rows as stored.
    pub height: u32,
    /// How the stored image has to be turned to be seen upright.
    pub orientation: Orientation,
}

/// What walking through an image without decoding it tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ImageHead {
    pub(crate) info: ImageInfo,
    /// Whether the file tells more than how the image looks.
    pub(crate) has_metadata: bool,
}

impl ImageInfo {
    /// The most pixels of an image, which bounds what decoding it can take.
    pub const MAX_PIXELS: u64 = 100_000_000;

    pub(crate) fn new(
        width: u32,
        height: u32,
        orientation: Orientation,
    ) -> Result<Self, AttachmentError> {
        match u64::from(width) * u64::from(height) {
            0 => Err(AttachmentError::Image),
            1..=Self::MAX_PIXELS => Ok(Self {
                width,
                height,
                orientation,
            }),
            _ => Err(AttachmentError::TooManyPixels),
        }
    }
}
