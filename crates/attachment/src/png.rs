// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! PNG images (W3C, third edition).

use spwk_shared_kernel::api::crc32;

use crate::attachment::AttachmentError;
use crate::byte_reader::ByteReader;
use crate::image::ImageHead;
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

/// The chunks up to the last. An error is the last one.
struct Chunks<'a> {
    /// What follows the chunks that were taken.
    rest: ByteReader<'a>,
    is_ended: bool,
}

impl<'a> Chunks<'a> {
    fn new(png: &'a [u8]) -> Result<Self, AttachmentError> {
        let mut rest = ByteReader(png);
        let is_png = rest.array() == Some(SIGNATURE);
        is_png
            .then_some(Self {
                rest,
                is_ended: false,
            })
            .ok_or(AttachmentError::Image)
    }
}

impl<'a> Iterator for Chunks<'a> {
    type Item = Result<Chunk<'a>, AttachmentError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_ended {
            return None;
        }
        let is_known = |chunk: &Chunk<'_>| {
            let is_critical = chunk.name[0].is_ascii_uppercase();
            !is_critical || LOOK.contains(&chunk.name)
        };
        let chunk = chunk(&mut self.rest).filter(is_known);
        self.is_ended = chunk.as_ref().is_none_or(|chunk| chunk.name == *b"IEND");
        Some(chunk.ok_or(AttachmentError::Image))
    }
}

fn chunk<'a>(rest: &mut ByteReader<'a>) -> Option<Chunk<'a>> {
    let length = usize::try_from(rest.u32()?).ok()?;
    let name = rest.array()?;
    let data = rest.take(length)?;
    let _checksum = rest.u32()?;
    Some(Chunk { name, data })
}

/// What the image is like and what else it holds.
pub(crate) fn head(png: &[u8]) -> Result<ImageHead, AttachmentError> {
    let mut chunks = Chunks::new(png)?;
    let first = chunks.next().ok_or(AttachmentError::Image)??;
    if first.name != *b"IHDR" || first.data.len() != HEADER {
        return Err(AttachmentError::Image);
    }
    let mut orientation = None;
    let mut has_pixels = false;
    let mut has_metadata = false;
    for chunk in &mut chunks {
        let chunk = chunk?;
        let is_exif = chunk.name == *b"eXIf";
        if is_exif {
            orientation.get_or_insert_with(|| Orientation::of_exif(chunk.data));
        }
        let is_bare = is_exif && Orientation::is_alone(chunk.data);
        has_metadata |= !LOOK.contains(&chunk.name) && !is_bare;
        has_pixels |= chunk.name == *b"IDAT";
    }
    has_metadata |= !chunks.rest.0.is_empty();
    let mut header = ByteReader(first.data);
    let (Some(width), Some(height), true) = (header.u32(), header.u32(), has_pixels) else {
        return Err(AttachmentError::Image);
    };
    let info = ImageInfo::new(width, height, orientation.unwrap_or_default())?;
    Ok(ImageHead { info, has_metadata })
}

/// The image without the chunks that do not say how it looks.
pub(crate) fn cleaned(png: &[u8]) -> Result<Vec<u8>, AttachmentError> {
    let orientation = head(png)?.info.orientation;
    let mut clean = SIGNATURE.to_vec();
    for chunk in Chunks::new(png)? {
        let chunk = chunk?;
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
