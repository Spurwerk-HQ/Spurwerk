// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! PNG images (W3C, third edition).

use spwk_shared_kernel::api::crc32;

use crate::attachment::AttachmentError;
use crate::byte_reader::ByteReader;
use crate::image::ImageInfo;
use crate::orientation::Orientation;

const SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";
/// The chunks that say how an image looks; every other one is left out. An animation keeps only
/// its still image.
const LOOK: [[u8; 4]; 16] = [
    *b"IHDR", *b"PLTE", *b"IDAT", *b"IEND", *b"tRNS", *b"cHRM", *b"gAMA", *b"iCCP", *b"sRGB",
    *b"cICP", *b"mDCV", *b"cLLI", *b"sBIT", *b"bKGD", *b"pHYs", *b"sPLT",
];
/// The length of the header in bytes.
const HEADER: usize = 13;

struct Chunk<'a> {
    name: [u8; 4],
    data: &'a [u8],
}

/// The chunks up to the last, with nothing that follows it.
fn chunks(png: &[u8]) -> Result<Vec<Chunk<'_>>, AttachmentError> {
    let mut rest = ByteReader(png);
    if rest.array() != Some(SIGNATURE) {
        return Err(AttachmentError::Image);
    }
    let mut chunks = Vec::new();
    loop {
        let chunk = chunk(&mut rest).ok_or(AttachmentError::Image)?;
        let is_critical = chunk.name[0].is_ascii_uppercase();
        if is_critical && !LOOK.contains(&chunk.name) {
            return Err(AttachmentError::Image);
        }
        let is_last = chunk.name == *b"IEND";
        chunks.push(chunk);
        if is_last {
            return Ok(chunks);
        }
    }
}

fn chunk<'a>(rest: &mut ByteReader<'a>) -> Option<Chunk<'a>> {
    let length = usize::try_from(rest.u32()?).ok()?;
    let name = rest.array()?;
    let data = rest.take(length)?;
    let _checksum = rest.u32()?;
    Some(Chunk { name, data })
}

/// What the image is like.
pub(crate) fn info(png: &[u8]) -> Result<ImageInfo, AttachmentError> {
    info_of(&chunks(png)?)
}

fn info_of(chunks: &[Chunk<'_>]) -> Result<ImageInfo, AttachmentError> {
    let [first, others @ ..] = chunks else {
        return Err(AttachmentError::Image);
    };
    let has_pixels = others.iter().any(|chunk| chunk.name == *b"IDAT");
    if first.name != *b"IHDR" || first.data.len() != HEADER || !has_pixels {
        return Err(AttachmentError::Image);
    }
    let mut header = ByteReader(first.data);
    let (Some(width), Some(height)) = (header.u32(), header.u32()) else {
        return Err(AttachmentError::Image);
    };
    let exif = others.iter().find(|chunk| chunk.name == *b"eXIf");
    let orientation = exif.map(|chunk| Orientation::of_exif(chunk.data));
    ImageInfo::new(width, height, orientation.unwrap_or_default())
}

/// The image without the chunks that do not say how it looks.
pub(crate) fn cleaned(png: &[u8]) -> Result<Vec<u8>, AttachmentError> {
    let chunks = chunks(png)?;
    let orientation = info_of(&chunks)?.orientation;
    let mut clean = SIGNATURE.to_vec();
    for chunk in &chunks {
        if LOOK.contains(&chunk.name) {
            write(&mut clean, chunk.name, chunk.data);
        }
        if chunk.name == *b"IHDR"
            && let Some(exif) = orientation.exif()
        {
            write(&mut clean, *b"eXIf", &exif);
        }
    }
    Ok(clean)
}

fn write(png: &mut Vec<u8>, name: [u8; 4], data: &[u8]) {
    let length = u32::try_from(data.len()).unwrap_or(u32::MAX);
    png.extend(length.to_be_bytes());
    let start = png.len();
    png.extend(name);
    png.extend(data);
    let checksum = crc32(png.get(start..).unwrap_or_default());
    png.extend(checksum.to_be_bytes());
}
