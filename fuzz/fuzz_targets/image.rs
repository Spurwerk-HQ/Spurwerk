// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decodes an image that anyone could have made.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_attachment::api::Attachment;
use spwk_image_decoder::api::decode;
use spwk_image_decoder::api::jpeg_head;
use spwk_image_decoder::api::thumbnail;

const SIDE: usize = 16;
/// Larger images only take the memory of the machine.
const MAX_PIXELS: u64 = 1_000_000;

fuzz_target!(|image: &[u8]| {
    let Ok(attachment) = Attachment::new(image, "") else {
        return;
    };
    let is_small = |width: u32, height: u32| u64::from(width) * u64::from(height) <= MAX_PIXELS;
    if !attachment
        .image()
        .is_some_and(|info| is_small(info.width, info.height))
    {
        return;
    }
    let _head = jpeg_head(&attachment);
    if let Ok(pixels) = decode(&attachment) {
        let count = pixels.width * pixels.height;
        assert_eq!(pixels.colour.len(), count * pixels.channels.count());
        assert!(pixels.opacity.is_none_or(|opacity| opacity.len() == count));
    }
    if let Ok(small) = thumbnail(&attachment, SIDE) {
        assert!(small.width.max(small.height) <= SIDE);
        assert_eq!(small.pixels.len(), small.width * small.height);
    }
});
