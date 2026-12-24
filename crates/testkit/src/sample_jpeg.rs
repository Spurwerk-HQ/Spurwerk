// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A small image in the format of cameras.

/// A JPEG image of 16 by 8 grey pixels in three channels.
#[must_use]
pub fn sample_jpeg() -> Vec<u8> {
    const LUMINANCE: u8 = 1;
    let mut jpeg = b"\xff\xd8".to_vec();
    let mut segment = |marker: u8, data: &[u8]| {
        let length = u16::try_from(data.len() + 2).unwrap_or(u16::MAX);
        jpeg.extend([0xff, marker]);
        jpeg.extend(length.to_be_bytes());
        jpeg.extend(data);
    };
    segment(0xe0, b"JFIF\0\x01\x02\0\0\x01\0\x01\0\0");
    // One table for all channels, in which every step is 1.
    segment(0xdb, &[&[0][..], &[1; 64]].concat());
    // Eight bits, 8 rows, 16 columns, and three channels of the same size.
    let channels = [LUMINANCE, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0];
    segment(0xc0, &[&[8, 0, 8, 0, 16, 3][..], &channels].concat());
    // One code of one bit in both tables: no difference, and the end of a block.
    for table in [0x00, 0x10] {
        let mut codes = vec![table, 1];
        codes.extend([0; 16]);
        segment(0xc4, &codes);
    }
    segment(0xda, &[3, LUMINANCE, 0, 2, 0, 3, 0, 0, 63, 0]);
    // Two bits for each of the three blocks of both squares, filled up with ones.
    jpeg.extend(b"\x00\x0f\xff\xd9");
    jpeg
}
