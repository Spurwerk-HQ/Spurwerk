// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An image as a camera could have written it.

use spwk_shared_kernel::api::crc32;

/// The columns of the image as stored.
const WIDTH: u8 = 32;
/// The rows of the image as stored.
const HEIGHT: u8 = 24;

/// A PNG image of 32 by 24 pixels that is to be turned a quarter with the clock, which names
/// `author` in its metadata.
#[must_use]
pub fn sample_photo(author: &str) -> Vec<u8> {
    let mut photo = b"\x89PNG\r\n\x1a\n".to_vec();
    // Eight bits each of red, green and blue.
    let header = [0, 0, 0, WIDTH, 0, 0, 0, HEIGHT, 8, 2, 0, 0, 0];
    chunk(&mut photo, *b"IHDR", &header);
    chunk(
        &mut photo,
        *b"tEXt",
        &[b"Author\0", author.as_bytes()].concat(),
    );
    // Exif data with nothing but the orientation 6.
    let exif = b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    chunk(&mut photo, *b"eXIf", exif);
    chunk(&mut photo, *b"IDAT", &compressed(&pixels()));
    chunk(&mut photo, *b"IEND", &[]);
    photo
}

/// The rows, each behind the byte that says that it is not filtered.
fn pixels() -> Vec<u8> {
    let row = |y: u8| {
        let row = (0..WIDTH).flat_map(move |x| [x * 7, y * 9, 160]);
        [0].into_iter().chain(row)
    };
    (0..HEIGHT).flat_map(row).collect()
}

/// A stream of zlib with one block that is not compressed (RFC 1950, RFC 1951 §3.2.4).
pub(crate) fn compressed(data: &[u8]) -> Vec<u8> {
    const LARGEST_PRIME: u32 = 65_521;
    let length = u16::try_from(data.len()).unwrap_or(u16::MAX);
    let mut stream = vec![0x78, 0x01, 0x01];
    stream.extend(length.to_le_bytes());
    stream.extend((!length).to_le_bytes());
    stream.extend(data);
    let (low, high) = data.iter().fold((1, 0), |(low, high), byte| {
        let low = (low + u32::from(*byte)) % LARGEST_PRIME;
        (low, (high + low) % LARGEST_PRIME)
    });
    stream.extend((high << 16 | low).to_be_bytes());
    stream
}

pub(crate) fn chunk(photo: &mut Vec<u8>, name: [u8; 4], data: &[u8]) {
    let length = u32::try_from(data.len()).unwrap_or(u32::MAX);
    photo.extend(length.to_be_bytes());
    let content = [&name, data].concat();
    photo.extend(crc32(&content).to_be_bytes());
    let end = photo.len() - 4;
    photo.splice(end..end, content);
}
