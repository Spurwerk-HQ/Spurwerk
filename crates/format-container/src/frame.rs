// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The frame profile: one Zstandard frame with its size and its checksum (RFC 8878).

use std::io;
use std::io::Read;

use zstd::bulk::Compressor;
use zstd::stream::read::Decoder;
use zstd::zstd_safe::CParameter;

use crate::limits;

const MAGIC: [u8; 4] = 0xfd2f_b528_u32.to_le_bytes();
/// The level of compression. Up to level 15 the frame of 5,000 pieces shrinks by a fourteenth and takes
/// more than twenty times as long.
const LEVEL: i32 = 3;

/// Why a frame gives no content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameError {
    /// The frame breaks its profile.
    Profile,
    /// The content is larger than allowed.
    TooLarge,
    /// The frame does not decompress to what it declares.
    Damaged,
}

/// The frame of `content`.
///
/// # Errors
///
/// Returns the error of the compressor.
pub fn compress(content: &[u8]) -> io::Result<Vec<u8>> {
    let mut compressor = Compressor::new(LEVEL)?;
    compressor.set_parameter(CParameter::ContentSizeFlag(true))?;
    compressor.set_parameter(CParameter::ChecksumFlag(true))?;
    compressor.set_parameter(CParameter::DictIdFlag(false))?;
    compressor.set_parameter(CParameter::WindowLog(limits::WINDOW_LOG))?;
    compressor.compress(content)
}

/// The size that the content of `frame` has, checked before anything is decompressed.
pub(crate) fn declared_size(frame: &[u8]) -> Result<usize, FrameError> {
    let header = frame.strip_prefix(&MAGIC).ok_or(FrameError::Profile)?;
    let (descriptor, rest) = header.split_first().ok_or(FrameError::Profile)?;
    // RFC 8878 §3.1.1.1.1: the size's length, a single segment, two unused bits, the checksum and
    // the length of a dictionary's ID.
    let size_flag = descriptor >> 6;
    let is_single_segment = descriptor & 0x20 != 0;
    let has_checksum = descriptor & 0x04 != 0;
    if descriptor & 0x1b != 0 || !has_checksum || (size_flag == 0 && !is_single_segment) {
        return Err(FrameError::Profile);
    }
    let rest = if is_single_segment {
        rest
    } else {
        let (window, rest) = rest.split_first().ok_or(FrameError::Profile)?;
        if window_size(*window) > 1 << limits::WINDOW_LOG {
            return Err(FrameError::TooLarge);
        }
        rest
    };
    let size = declared(size_flag, rest).ok_or(FrameError::Profile)?;
    // The window of a single segment is its whole content (§3.1.1.1.2).
    let bound = if is_single_segment {
        1 << limits::WINDOW_LOG
    } else {
        limits::PART
    };
    usize::try_from(size)
        .ok()
        .filter(|size| *size <= bound)
        .ok_or(FrameError::TooLarge)
}

/// RFC 8878 §3.1.1.1.2.
fn window_size(descriptor: u8) -> u64 {
    let base = 1_u64 << (10 + (descriptor >> 3));
    base + base / 8 * u64::from(descriptor & 7)
}

/// RFC 8878 §3.1.1.1.4.
fn declared(size_flag: u8, bytes: &[u8]) -> Option<u64> {
    match size_flag {
        0 => bytes.first().map(|size| u64::from(*size)),
        1 => {
            let size = bytes.first_chunk().map(|size| u16::from_le_bytes(*size));
            size.map(|size| u64::from(size) + 256)
        }
        2 => {
            let size = bytes.first_chunk().map(|size| u32::from_le_bytes(*size));
            size.map(u64::from)
        }
        _ => bytes.first_chunk().map(|size| u64::from_le_bytes(*size)),
    }
}

/// The content of a frame, whose checksum is right.
///
/// # Errors
///
/// The error says why the frame gives no content.
pub fn decompress(frame: &[u8]) -> Result<Vec<u8>, FrameError> {
    let size = declared_size(frame)?;
    let mut content = Vec::new();
    let rest = read_bounded(frame, size, &mut content).or(Err(FrameError::Damaged))?;
    if content.len() != size {
        return Err(FrameError::Damaged);
    }
    if rest != 0 {
        return Err(FrameError::Profile);
    }
    Ok(content)
}

/// Decompresses at most one byte more than `size` and returns how many bytes follow the frame.
fn read_bounded(frame: &[u8], size: usize, content: &mut Vec<u8>) -> io::Result<usize> {
    let mut decoder = Decoder::with_buffer(frame)?.single_frame();
    decoder.window_log_max(limits::WINDOW_LOG)?;
    let bound = u64::try_from(size).map_or(u64::MAX, |size| size.saturating_add(1));
    decoder.by_ref().take(bound).read_to_end(content)?;
    Ok(decoder.finish().len())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn gives_back_the_content(content in prop::collection::vec(any::<u8>(), 0..3000)) {
            let frame = compress(&content).unwrap();
            prop_assert_eq!(declared_size(&frame), Ok(content.len()));
            prop_assert_eq!(decompress(&frame), Ok(content));
        }

        #[test]
        fn no_bytes_make_it_panic(bytes in prop::collection::vec(any::<u8>(), 0..60)) {
            let _content = decompress(&[&MAGIC[..], &bytes].concat());
        }
    }

    #[test]
    fn large_contents_keep_to_the_window() {
        let content = vec![7; 20 << 20];
        let frame = compress(&content).unwrap();
        assert_eq!(
            decompress(&frame).map(|content| content.len()),
            Ok(20 << 20)
        );
    }

    #[test]
    fn refuses_what_the_profile_forbids() {
        let frame = compress(b"content").unwrap();
        let two = [frame.clone(), frame.clone()].concat();
        assert_eq!(decompress(&two), Err(FrameError::Profile));
        let skippable = [&0x184d_2a50_u32.to_le_bytes()[..], &[0; 4], &frame].concat();
        assert_eq!(decompress(&skippable), Err(FrameError::Profile));
        let mut without_checksum = Compressor::new(LEVEL).unwrap();
        let frame = without_checksum.compress(b"content").unwrap();
        assert_eq!(decompress(&frame), Err(FrameError::Profile));
    }

    #[test]
    fn a_declared_size_beyond_the_bound_is_refused_unread() {
        // Four bytes of size behind a window of 8 MB.
        let window = (limits::WINDOW_LOG - 10) << 3;
        let too_large = u32::try_from(limits::PART + 1).unwrap().to_le_bytes();
        let mut frame = MAGIC.to_vec();
        frame.push(0x84);
        frame.push(u8::try_from(window).unwrap());
        frame.extend(too_large);
        assert_eq!(decompress(&frame), Err(FrameError::TooLarge));
    }

    #[test]
    fn a_wrong_checksum_is_damage() {
        let mut frame = compress(b"content").unwrap();
        *frame.last_mut().unwrap() ^= 1;
        assert_eq!(decompress(&frame), Err(FrameError::Damaged));
    }
}
