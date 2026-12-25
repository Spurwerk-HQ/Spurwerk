// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The container of an MSI, a compound file after [MS-CFB], whose streams are changed in place.

use std::ops::Range;

const SIGNATURE: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
/// The first numbers of the sector table that stand for no further sector.
const FIRST_SPECIAL: u32 = 0xffff_fffc;
/// Where the header names the first 109 sectors of the sector table.
const TABLE_SECTORS: Range<usize> = 76..512;

const ENTRY_LENGTH: usize = 128;
const STREAM: u8 = 2;
const ROOT: u8 = 5;
/// Where an entry of the directory holds the times of creation and of the last change.
const ENTRY_TIMES: Range<usize> = 100..116;

/// Why an MSI could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum CompoundFileError {
    #[error("the file is no compound file")]
    Signature,
    #[error("the compound file is damaged")]
    Damaged,
    #[error("a stream has to keep its length")]
    Length,
}

/// A stream with its name.
#[derive(Debug)]
pub(super) struct Stream {
    pub(super) name: String,
    /// The places of its content in the file, in order.
    places: Vec<Range<usize>>,
}

/// A compound file in memory.
#[derive(Debug)]
pub(super) struct CompoundFile {
    bytes: Vec<u8>,
    /// The places of the entries of the directory.
    entries: Vec<usize>,
    streams: Vec<Stream>,
}

/// The sectors of one size and the table that chains them.
struct Sectors {
    size: usize,
    next: Vec<u32>,
}

impl Sectors {
    /// The numbers of the sectors from `first` on.
    fn chain(&self, first: u32) -> Result<Vec<usize>, CompoundFileError> {
        let mut chain = Vec::new();
        let mut sector = first;
        while sector < FIRST_SPECIAL {
            // A chain longer than the table runs in a circle.
            if chain.len() == self.next.len() {
                return Err(CompoundFileError::Damaged);
            }
            let index = usize::try_from(sector).map_err(damaged)?;
            chain.push(index);
            sector = *self.next.get(index).ok_or(CompoundFileError::Damaged)?;
        }
        Ok(chain)
    }
}

impl CompoundFile {
    pub(super) fn parse(bytes: Vec<u8>) -> Result<Self, CompoundFileError> {
        if bytes.get(..SIGNATURE.len()) != Some(&SIGNATURE) {
            return Err(CompoundFileError::Signature);
        }
        let size = 1_usize << number_16(&bytes, 30)?.min(16);
        let small_size = 1_usize << number_16(&bytes, 32)?.min(16);
        let limit = length(&bytes, 56)?;
        let sectors = Sectors {
            size,
            next: table(&bytes, size)?,
        };
        let content = |first: u32| -> Result<Vec<usize>, CompoundFileError> {
            let chain = sectors.chain(first)?;
            Ok(chain
                .into_iter()
                .map(|sector| place(sector, size))
                .collect())
        };

        let small_table = content(number(&bytes, 60)?)?;
        let small = Sectors {
            size: small_size,
            next: numbers(&bytes, &small_table, size)?,
        };
        let directory = content(number(&bytes, 48)?)?;
        let entries: Vec<usize> = directory
            .iter()
            .flat_map(|start| (*start..start + size).step_by(ENTRY_LENGTH))
            .collect();
        let root = entries
            .iter()
            .find(|one| bytes.get(**one + 66) == Some(&ROOT));
        let root = root.ok_or(CompoundFileError::Damaged)?;
        let small_content = content(number(&bytes, root + 116)?)?;

        let mut streams = Vec::new();
        for entry in entries
            .iter()
            .filter(|one| bytes.get(**one + 66) == Some(&STREAM))
        {
            let first = number(&bytes, entry + 116)?;
            let length = length(&bytes, entry + 120)?;
            let starts = if length < limit {
                let chain = small.chain(first)?.into_iter();
                chain
                    .map(|sector| {
                        let offset = sector * small.size;
                        let start = small_content.get(offset / size);
                        start.map(|start| start + offset % size)
                    })
                    .collect::<Option<Vec<_>>>()
                    .ok_or(CompoundFileError::Damaged)?
            } else {
                content(first)?
            };
            let size = if length < limit { small.size } else { size };
            streams.push(Stream {
                name: name(&bytes, *entry)?,
                places: places(&starts, size, length, bytes.len())?,
            });
        }
        Ok(Self {
            bytes,
            entries,
            streams,
        })
    }

    pub(super) fn streams(&self) -> &[Stream] {
        &self.streams
    }

    pub(super) fn read(&self, stream: &Stream) -> Vec<u8> {
        let places = stream.places.iter();
        let content = places.filter_map(|place| self.bytes.get(place.clone()));
        content.flatten().copied().collect()
    }

    /// Replaces the content of the stream at `index` with one of the same length.
    pub(super) fn write(&mut self, index: usize, content: &[u8]) -> Result<(), CompoundFileError> {
        let places = self.streams.get(index).map(|stream| &stream.places);
        let places = places.ok_or(CompoundFileError::Damaged)?;
        if places.iter().map(Range::len).sum::<usize>() != content.len() {
            return Err(CompoundFileError::Length);
        }
        let mut rest = content;
        for place in places {
            let (part, following) = rest.split_at(place.len());
            if let Some(target) = self.bytes.get_mut(place.clone()) {
                target.copy_from_slice(part);
            }
            rest = following;
        }
        Ok(())
    }

    /// Removes the times that the container notes for its entries.
    pub(super) fn clear_times(&mut self) {
        for entry in &self.entries {
            let times = entry + ENTRY_TIMES.start..entry + ENTRY_TIMES.end;
            if let Some(times) = self.bytes.get_mut(times) {
                times.fill(0);
            }
        }
    }

    pub(super) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Reads the sector table, whose own sectors the header and further lists name.
fn table(bytes: &[u8], size: usize) -> Result<Vec<u32>, CompoundFileError> {
    let per_list = size / 4;
    let mut named = numbers_in(bytes, TABLE_SECTORS)?;
    let mut list = number(bytes, 68)?;
    while list < FIRST_SPECIAL {
        let start = place(usize::try_from(list).map_err(damaged)?, size);
        let mut more = numbers_in(bytes, start..start + size)?;
        list = more.pop().ok_or(CompoundFileError::Damaged)?;
        named.extend(more);
        if named.len() > bytes.len() / size + per_list + TABLE_SECTORS.len() {
            return Err(CompoundFileError::Damaged);
        }
    }
    let named = named.into_iter().filter(|sector| *sector < FIRST_SPECIAL);
    let starts: Result<Vec<_>, _> = named
        .map(|sector| usize::try_from(sector).map(|sector| place(sector, size)))
        .collect();
    numbers(bytes, &starts.map_err(damaged)?, size)
}

/// Where a sector lies; the header takes the place of one.
const fn place(sector: usize, size: usize) -> usize {
    (sector + 1) * size
}

/// The places of a content of `length` bytes that begins at the first of `starts`.
fn places(
    starts: &[usize],
    size: usize,
    length: usize,
    end: usize,
) -> Result<Vec<Range<usize>>, CompoundFileError> {
    let mut rest = length;
    let mut places = Vec::new();
    for start in starts {
        let part = rest.min(size);
        places.push(*start..start + part);
        rest -= part;
    }
    let inside = places.iter().all(|place| place.end <= end);
    if rest == 0 && inside {
        Ok(places)
    } else {
        Err(CompoundFileError::Damaged)
    }
}

fn name(bytes: &[u8], entry: usize) -> Result<String, CompoundFileError> {
    // The length counts the zero at the end.
    let length = usize::from(number_16(bytes, entry + 64)?).saturating_sub(2);
    let name = bytes.get(entry..entry + length);
    let (name, _) = name.ok_or(CompoundFileError::Damaged)?.as_chunks();
    let units: Vec<u16> = name.iter().copied().map(u16::from_le_bytes).collect();
    Ok(String::from_utf16_lossy(&units))
}
fn numbers(bytes: &[u8], starts: &[usize], size: usize) -> Result<Vec<u32>, CompoundFileError> {
    let parts = starts
        .iter()
        .map(|start| numbers_in(bytes, *start..start + size));
    Ok(parts.collect::<Result<Vec<_>, _>>()?.concat())
}

fn numbers_in(bytes: &[u8], place: Range<usize>) -> Result<Vec<u32>, CompoundFileError> {
    let content = bytes.get(place).ok_or(CompoundFileError::Damaged)?;
    let (numbers, _) = content.as_chunks();
    Ok(numbers.iter().copied().map(u32::from_le_bytes).collect())
}
/// The number of 32 bits at `offset`.
pub(super) fn number(bytes: &[u8], offset: usize) -> Result<u32, CompoundFileError> {
    let four = bytes.get(offset..offset + 4);
    let four = four.and_then(|four| four.try_into().ok());
    four.map(u32::from_le_bytes)
        .ok_or(CompoundFileError::Damaged)
}

/// The number of 32 bits at `offset` as a length or a place.
pub(super) fn length(bytes: &[u8], offset: usize) -> Result<usize, CompoundFileError> {
    usize::try_from(number(bytes, offset)?).map_err(damaged)
}

/// The number of 16 bits at `offset`.
pub(super) fn number_16(bytes: &[u8], offset: usize) -> Result<u16, CompoundFileError> {
    let two = bytes.get(offset..offset + 2);
    let two = two.and_then(|two| two.try_into().ok());
    two.map(u16::from_le_bytes)
        .ok_or(CompoundFileError::Damaged)
}

/// A number that this computer cannot address belongs to no file that it can read.
fn damaged<E>(_: E) -> CompoundFileError {
    CompoundFileError::Damaged
}
