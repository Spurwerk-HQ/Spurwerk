// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Images of every kind that a user may attach.

use crate::sample_jpeg::sample_jpegs;
use crate::sample_photo::sample_photo;
use crate::sample_png::sample_pngs;

/// An image of every kind that programs write, each with the name of its file. Two PNG images whose
/// names differ only in `-interlaced` have the same pixels.
#[must_use]
pub fn sample_images() -> Vec<(&'static str, Vec<u8>)> {
    let photo = ("photo-with-metadata.png", sample_photo("Mira Beispiel"));
    let images = [photo].into_iter().chain(sample_jpegs());
    images.chain(sample_pngs()).collect()
}
