// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Small grey images in the format of cameras.

const LUMINANCE: u8 = 1;
/// The markers of a frame that comes in one scan and of one that comes in several.
const BASELINE: u8 = 0xc0;
const PROGRESSIVE: u8 = 0xc2;

/// How an image is coded. All look the same.
struct Coding<'a> {
    channels: u8,
    is_progressive: bool,
    /// The number of blocks after which the coding starts anew, or 0.
    restart: u8,
    /// The segments that stand before the picture.
    head: &'a [(u8, &'a [u8])],
}

impl Coding<'_> {
    const USUAL: Self = Self {
        channels: 3,
        is_progressive: false,
        restart: 0,
        head: &[(0xe0, b"JFIF\0\x01\x02\0\0\x01\0\x01\0\0")],
    };
}

/// A JPEG image of 16 by 8 grey pixels in three channels.
#[must_use]
pub fn sample_jpeg() -> Vec<u8> {
    jpeg(&Coding::USUAL)
}

/// A JPEG image of every kind that programs write, each with a name.
pub(crate) fn sample_jpegs() -> Vec<(&'static str, Vec<u8>)> {
    // Exif data in little-endian order with nothing but the orientation 8.
    const TURNED: &[u8] =
        b"Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x08\0\0\0\0\0\0\0";
    const INKS: &[u8] = b"Adobe\0\x64\0\0\0\0\x02";
    let coded = |coding: Coding<'_>| jpeg(&coding);
    vec![
        ("usual.jpg", sample_jpeg()),
        (
            "progressive.jpg",
            coded(Coding {
                is_progressive: true,
                ..Coding::USUAL
            }),
        ),
        (
            "grey.jpg",
            coded(Coding {
                channels: 1,
                ..Coding::USUAL
            }),
        ),
        (
            "inks.jpg",
            coded(Coding {
                channels: 4,
                head: &[(0xee, INKS)],
                ..Coding::USUAL
            }),
        ),
        (
            "turned.jpg",
            coded(Coding {
                head: &[(0xe1, TURNED)],
                ..Coding::USUAL
            }),
        ),
        (
            "restarts.jpg",
            coded(Coding {
                restart: 1,
                ..Coding::USUAL
            }),
        ),
    ]
}

fn jpeg(coding: &Coding<'_>) -> Vec<u8> {
    let channels = LUMINANCE..=coding.channels;
    let count = coding.channels;
    let mut jpeg = b"\xff\xd8".to_vec();
    for (marker, data) in coding.head {
        write(&mut jpeg, *marker, data);
    }
    // One table for all channels, in which every step is 1.
    write(&mut jpeg, 0xdb, &[&[0][..], &[1; 64]].concat());
    // Eight bits, 8 rows, 16 columns, and channels of the same size.
    let mut frame = vec![8, 0, 8, 0, 16, count];
    frame.extend(channels.clone().flat_map(|channel| [channel, 0x11, 0]));
    let kind = if coding.is_progressive {
        PROGRESSIVE
    } else {
        BASELINE
    };
    write(&mut jpeg, kind, &frame);
    // One code of one bit in both tables: no difference, and the end of a block.
    for table in [0x00, 0x10] {
        let mut codes = vec![table, 1];
        codes.extend([0; 16]);
        write(&mut jpeg, 0xc4, &codes);
    }
    if coding.restart > 0 {
        write(&mut jpeg, 0xdd, &[0, coding.restart]);
    }
    let all: Vec<_> = channels.clone().collect();
    if coding.is_progressive {
        // The first scan has the averages, one bit for each block; then come the details of each
        // channel.
        scan(&mut jpeg, &all, [0, 0]);
        jpeg.extend(padded(2 * count));
        for channel in channels {
            scan(&mut jpeg, &[channel], [1, 63]);
            jpeg.extend(padded(2));
        }
    } else {
        scan(&mut jpeg, &all, [0, 63]);
        // Two bits for each block of both squares.
        if coding.restart > 0 {
            jpeg.extend(padded(2 * count));
            jpeg.extend(b"\xff\xd0");
            jpeg.extend(padded(2 * count));
        } else {
            jpeg.extend(padded(4 * count));
        }
    }
    jpeg.extend(b"\xff\xd9");
    jpeg
}

fn write(jpeg: &mut Vec<u8>, marker: u8, data: &[u8]) {
    let length = u16::try_from(data.len() + 2).unwrap_or(u16::MAX);
    jpeg.extend([0xff, marker]);
    jpeg.extend(length.to_be_bytes());
    jpeg.extend(data);
}

/// The header of a scan with the coefficients of these channels from the first to the last.
fn scan(jpeg: &mut Vec<u8>, channels: &[u8], [first, last]: [u8; 2]) {
    let count = u8::try_from(channels.len()).unwrap_or(u8::MAX);
    let mut header = vec![count];
    header.extend(channels.iter().flat_map(|channel| [*channel, 0]));
    header.extend([first, last, 0]);
    write(jpeg, 0xda, &header);
}

/// So many zero bits, filled up with ones to whole bytes.
fn padded(bits: u8) -> Vec<u8> {
    let mut bytes = vec![0; usize::from(bits / 8)];
    let left = bits % 8;
    bytes.extend((left > 0).then_some(0xff >> left));
    bytes
}
