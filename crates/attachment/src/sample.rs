// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Images with everything that has to go and that has to stay.

use spwk_shared_kernel::api::crc32;

/// What no attachment may hold.
pub(crate) const SECRET: &str = "someone at home";
/// What stands for a colour profile.
pub(crate) const PROFILE: &str = "colour profile";
/// Coded pixels with a stuffed byte and a restart in them.
pub(crate) const PIXELS: &[u8] = b"\x12\xff\0\x34\xff\xd0\x56";

/// Exif data in little-endian order with a text before the orientation, which turns the image a
/// quarter with the clock.
fn exif() -> Vec<u8> {
    let mut exif = b"II\x2a\0\x08\0\0\0\x02\0".to_vec();
    exif.extend(b"\x0e\x01\x02\0\x10\0\0\0\x26\0\0\0");
    exif.extend(b"\x12\x01\x03\0\x01\0\0\0\x06\0\0\0");
    exif.extend([0; 4]);
    exif.extend(SECRET.as_bytes());
    exif.push(0);
    exif
}

/// 40 columns and 30 rows, whose pixels no decoder reads.
pub(crate) fn jpeg() -> Vec<u8> {
    let mut jpeg = b"\xff\xd8".to_vec();
    let mut segment = |marker: u8, parts: &[&[u8]]| {
        let data = parts.concat();
        jpeg.extend([0xff, 0xff, marker]);
        jpeg.extend(u16::try_from(data.len() + 2).unwrap().to_be_bytes());
        jpeg.extend(data);
    };
    let secret = SECRET.as_bytes();
    segment(0xe0, &[b"JFIF\0\x01\x02\0\0\x01\0\x01\x01\x05", secret]);
    segment(0xe1, &[b"Exif\0\0", &exif()]);
    segment(0xe1, &[b"http://ns.adobe.com/xap/1.0/\0", secret]);
    segment(0xe2, &[b"ICC_PROFILE\0\x01\x01", PROFILE.as_bytes()]);
    segment(0xe2, &[b"MPF\0", secret]);
    segment(0xed, &[b"Photoshop 3.0\0", secret]);
    segment(0xee, &[b"Adobe\0\x64\0\0\0\0\x01"]);
    segment(0xfe, &[secret]);
    segment(0xdb, &[&[1; 65]]);
    segment(0xc0, &[b"\x08\0\x1e\0\x28\x01\x01\x11\0"]);
    segment(0xda, &[b"\x01\x01\0\0\x3f\0"]);
    jpeg.extend(PIXELS);
    jpeg.extend(b"\xff\xd9");
    jpeg.extend(secret);
    jpeg
}

/// 40 columns and 30 rows, whose pixels no decoder reads.
pub(crate) fn png() -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8; 4], parts: &[&[u8]]| {
        let data = parts.concat();
        png.extend(u32::try_from(data.len()).unwrap().to_be_bytes());
        let content = [name, data.as_slice()].concat();
        png.extend(&content);
        png.extend(crc32(&content).to_be_bytes());
    };
    let secret = SECRET.as_bytes();
    chunk(b"IHDR", &[&[0, 0, 0, 40, 0, 0, 0, 30, 8, 0, 0, 0, 0]]);
    chunk(b"iCCP", &[PROFILE.as_bytes(), b"\0\0"]);
    chunk(b"tEXt", &[b"Author\0", secret]);
    chunk(b"iTXt", &[b"XML:com.adobe.xmp\0\0\0\0\0", secret]);
    chunk(b"tIME", &[&[7, 0xea, 12, 24, 0, 0, 0]]);
    chunk(b"eXIf", &[&exif()]);
    chunk(b"IDAT", &[PIXELS]);
    chunk(b"IEND", &[]);
    png.extend(secret);
    png
}
