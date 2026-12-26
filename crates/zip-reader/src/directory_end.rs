// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The record at the end of an archive, which says how many files there are (APPNOTE 4.3.16).

use std::io::Read;
use std::io::Seek;
use std::io::SeekFrom;

use crate::zip_problem::ZipProblem;

const SIGNATURE: &[u8] = b"PK\x05\x06";
/// The record without the comment that follows it.
const RECORD_BYTES: usize = 22;
/// The record with the longest comment.
const MOST_BYTES: u64 = RECORD_BYTES as u64 + u16::MAX as u64;

/// What an archive says about its directory.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DirectoryEnd {
    /// The number of files and folders.
    pub(crate) files: usize,
    /// The size of the directory in bytes.
    pub(crate) size: u64,
}

/// What the archive in `source` says about its directory.
///
/// The record has to be the last one, to end with the archive and to lie right behind the directory
/// that it names, so that every program finds the same directory. An archive in the 64-bit form,
/// which nothing for Spurwerk needs, is refused.
pub(crate) fn read(source: &mut (impl Read + Seek)) -> Result<DirectoryEnd, ZipProblem> {
    let length = source.seek(SeekFrom::End(0)).map_err(ZipProblem::Io)?;
    let tail_start = length.saturating_sub(MOST_BYTES);
    let start = SeekFrom::Start(tail_start);
    source.seek(start).map_err(ZipProblem::Io)?;
    let mut tail = Vec::new();
    let mut end = source.take(MOST_BYTES);
    end.read_to_end(&mut tail).map_err(ZipProblem::Io)?;

    let mut places = tail.windows(SIGNATURE.len());
    let place = places.rposition(|bytes| bytes == SIGNATURE);
    let place = place.ok_or(ZipProblem::Damaged)?;
    let (_, record) = tail.split_at(place);
    let record_start = tail_start.saturating_add(place as u64);
    parse(record, record_start).ok_or(ZipProblem::Damaged)
}

/// What `record` says, which begins at `start` and ends with the archive.
fn parse(record: &[u8], start: u64) -> Option<DirectoryEnd> {
    let short = |at: usize| {
        Some(u16::from_le_bytes(
            record.get(at..)?.first_chunk().copied()?,
        ))
    };
    let long = |at: usize| {
        Some(u32::from_le_bytes(
            record.get(at..)?.first_chunk().copied()?,
        ))
    };
    let (files, size, directory) = (short(10)?, long(12)?, long(16)?);
    let comment = usize::from(short(20)?);
    let is_large = files == u16::MAX || size == u32::MAX || directory == u32::MAX;
    let is_last = record.len().checked_sub(RECORD_BYTES) == Some(comment);
    let directory_end = u64::from(directory).checked_add(size.into())?;
    (!is_large && is_last && directory_end == start).then_some(DirectoryEnd {
        files: files.into(),
        size: size.into(),
    })
}
