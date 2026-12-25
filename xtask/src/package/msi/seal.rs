// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Replaces what WiX takes from the clock and from chance in a finished MSI (ADR-0035 rule 2).

use std::ops::Range;

use crate::package::msi::compound_file::CompoundFile;
use crate::package::msi::compound_file::CompoundFileError;
use crate::package::msi::compound_file::length;
use crate::package::msi::compound_file::number;
use crate::package::msi::compound_file::number_16;
use crate::package::msi::guid;

const SUMMARY: &str = "\u{5}SummaryInformation";
/// The properties of the summary information that hold the `PackageCode`, the time of creation and the
/// time of the last change ([MS-OLEPS]).
const PACKAGE_CODE: u32 = 9;
const TIMES: [u32; 2] = [12, 13];
/// Where the header of a property set names the place of its section.
const SECTION: usize = 44;

/// Seconds from 1601, where Windows counts from, to 1970.
const EPOCH: u64 = 11_644_473_600;
const TICKS_PER_SECOND: u64 = 10_000_000;

const CABINET: &[u8] = b"MSCF";
/// The length of the fixed part of a file's entry in a cabinet, and where its date and time are.
const CABINET_ENTRY: usize = 16;
const CABINET_TIME: Range<usize> = 10..14;
/// 1 January 1980, 00:00: the first moment that a cabinet can name.
const CABINET_START: [u8; 4] = [0x21, 0, 0, 0];

/// Writes times that depend on `source_time` only, in seconds since 1970, and a `PackageCode` that
/// depends on the content.
pub(super) fn seal(bytes: Vec<u8>, source_time: u64) -> Result<Vec<u8>, CompoundFileError> {
    let mut file = CompoundFile::parse(bytes)?;
    file.clear_times();
    reset_cabinets(&mut file)?;

    let mut streams = file.streams().iter();
    let index = streams.position(|stream| stream.name == SUMMARY);
    let index = index.ok_or(CompoundFileError::Damaged)?;
    let stream = file.streams().get(index);
    let mut summary = file.read(stream.ok_or(CompoundFileError::Damaged)?);
    let ticks = (source_time + EPOCH) * TICKS_PER_SECOND;
    for property in TIMES {
        overwrite(&mut summary, property, &ticks.to_le_bytes())?;
    }
    let blank = guid::of(b"");
    overwrite(&mut summary, PACKAGE_CODE, blank.as_bytes())?;
    file.write(index, &summary)?;
    overwrite(
        &mut summary,
        PACKAGE_CODE,
        guid::of(file.bytes()).as_bytes(),
    )?;
    file.write(index, &summary)?;
    Ok(file.bytes().to_vec())
}

/// Removes the times that Windows notes in the container whenever it changes an MSI.
pub(super) fn clear_times(bytes: Vec<u8>) -> Result<Vec<u8>, CompoundFileError> {
    let mut file = CompoundFile::parse(bytes)?;
    file.clear_times();
    Ok(file.bytes().to_vec())
}

/// Overwrites the value of `property`, which has the length of `value`.
fn overwrite(summary: &mut [u8], property: u32, value: &[u8]) -> Result<(), CompoundFileError> {
    let section = length(summary, SECTION)?;
    let count = length(summary, section + 4)?;
    let first = section + 8;
    let entries = (0..count).map(|index| first + index * 8);
    let mut entries = entries.take_while(|entry| *entry < summary.len());
    let entry = entries.find(|entry| number(summary, *entry) == Ok(property));
    let value_place = section + length(summary, entry.ok_or(CompoundFileError::Damaged)? + 4)?;
    // A type comes first, and the length of a text follows it.
    let start = value_place + if property == PACKAGE_CODE { 8 } else { 4 };
    let target = summary.get_mut(start..start + value.len());
    target
        .ok_or(CompoundFileError::Damaged)?
        .copy_from_slice(value);
    Ok(())
}

/// Gives every file in the cabinets the same time, because a cabinet holds the local one.
fn reset_cabinets(file: &mut CompoundFile) -> Result<(), CompoundFileError> {
    for index in 0..file.streams().len() {
        let stream = file.streams().get(index);
        let mut cabinet = file.read(stream.ok_or(CompoundFileError::Damaged)?);
        if !cabinet.starts_with(CABINET) {
            continue;
        }
        let mut entry = length(&cabinet, 16)?;
        for _ in 0..number_16(&cabinet, 28)? {
            let time = entry + CABINET_TIME.start..entry + CABINET_TIME.end;
            let time = cabinet.get_mut(time).ok_or(CompoundFileError::Damaged)?;
            time.copy_from_slice(&CABINET_START);
            let name = cabinet.get(entry + CABINET_ENTRY..);
            let mut name = name.ok_or(CompoundFileError::Damaged)?.iter();
            let end = name.position(|byte| *byte == 0);
            entry += CABINET_ENTRY + end.ok_or(CompoundFileError::Damaged)? + 1;
        }
        file.write(index, &cabinet)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECTOR: usize = 512;
    const SMALL_SECTOR: usize = 64;
    const END: u32 = 0xffff_fffe;
    /// The time that the summary information of `installer` holds first.
    const CLOCK: u64 = 77;

    fn put(bytes: &mut [u8], offset: usize, value: &[u8]) {
        bytes[offset..offset + value.len()].copy_from_slice(value);
    }

    fn put_all(bytes: &mut [u8], offset: usize, values: &[u32]) {
        for (index, value) in values.iter().enumerate() {
            put(bytes, offset + index * 4, &value.to_le_bytes());
        }
    }

    fn summary(package_code: &str) -> Vec<u8> {
        let mut summary = vec![0; 168];
        put_all(&mut summary, SECTION, &[48]);
        put_all(
            &mut summary,
            48,
            &[120, 3, 12, 32, 13, 44, PACKAGE_CODE, 56],
        );
        put(&mut summary, 84, &CLOCK.to_le_bytes());
        put(&mut summary, 96, &CLOCK.to_le_bytes());
        put_all(&mut summary, 104, &[30, 39]);
        put(&mut summary, 112, package_code.as_bytes());
        summary
    }

    fn cabinet(time: u8, content: u8) -> Vec<u8> {
        let mut cabinet = vec![0; 64];
        put(&mut cabinet, 0, CABINET);
        put_all(&mut cabinet, 16, &[36]);
        put(&mut cabinet, 28, &[1]);
        put(&mut cabinet, 36 + CABINET_TIME.start, &[time; 4]);
        put(&mut cabinet, 36 + CABINET_ENTRY, b"a\0");
        cabinet[63] = content;
        cabinet
    }

    /// Four sectors after the header: the sector table, the directory, the table of small sectors
    /// and the small sectors, of which the summary information takes the first, second and fourth.
    fn installer(package_code: &str, time: u8, content: u8) -> Vec<u8> {
        let mut bytes = vec![0; 5 * SECTOR];
        put(
            &mut bytes,
            0,
            &[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1],
        );
        put(&mut bytes, 30, &[9, 0, 6, 0]);
        put_all(&mut bytes, 48, &[1, 0, 4096, 2, 1, END, 0, 0]);
        put(&mut bytes, 80, &[0xff; 432]);
        put_all(&mut bytes, SECTOR, &[0xffff_fffd, END, END, END]);
        put_all(&mut bytes, 3 * SECTOR, &[1, 3, END, END]);
        for (index, name, kind, first, length) in [
            (0, "Root Entry", 5_u8, 3, 256),
            (1, SUMMARY, 2, 0, 168),
            (2, "cabinet", 2, 2, 64),
        ] {
            let entry = 2 * SECTOR + index * 128;
            for (index, unit) in name.encode_utf16().enumerate() {
                put(&mut bytes, entry + index * 2, &unit.to_le_bytes());
            }
            let name_length = u16::try_from(name.len() * 2 + 2).unwrap();
            put(&mut bytes, entry + 64, &name_length.to_le_bytes());
            put(&mut bytes, entry + 66, &[kind]);
            put(&mut bytes, entry + 100, &[time; 16]);
            put_all(&mut bytes, entry + 116, &[first, length, 0]);
        }
        let summary = summary(package_code);
        for (part, sector) in summary.chunks(SMALL_SECTOR).zip([0, 1, 3]) {
            put(&mut bytes, 4 * SECTOR + sector * SMALL_SECTOR, part);
        }
        put(
            &mut bytes,
            4 * SECTOR + 2 * SMALL_SECTOR,
            &cabinet(time, content),
        );
        bytes
    }

    const CODE: &str = "{3F976F6E-8CCF-409A-8828-B924DB2A8E79}";
    const OTHER_CODE: &str = "{11111111-2222-4333-8444-555555555555}";

    #[test]
    fn clock_and_chance_leave_no_trace() {
        let first = seal(installer(CODE, 1, 5), 1_000).unwrap();
        let second = seal(installer(OTHER_CODE, 2, 5), 1_000).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn another_content_has_another_package_code() {
        let read_code = |bytes: Vec<u8>| {
            let file = CompoundFile::parse(bytes).unwrap();
            file.read(&file.streams()[0])[112..150].to_vec()
        };
        let first = read_code(seal(installer(CODE, 1, 5), 1_000).unwrap());
        let second = read_code(seal(installer(CODE, 1, 6), 1_000).unwrap());
        assert_ne!(first, second);
        assert_ne!(first, CODE.as_bytes());
    }

    #[test]
    fn the_summary_names_the_time_of_the_source() {
        let file = CompoundFile::parse(seal(installer(CODE, 1, 5), 0).unwrap()).unwrap();
        let summary = file.read(&file.streams()[0]);
        let expected = 116_444_736_000_000_000_u64.to_le_bytes();
        assert_eq!(summary[84..92], expected);
        assert_eq!(summary[96..104], expected);
    }

    #[test]
    fn a_damaged_file_is_an_error() {
        let whole = installer(CODE, 1, 5);
        assert_eq!(seal(Vec::new(), 0), Err(CompoundFileError::Signature));
        for length in [8, 100, 600, 1_100, 1_600, 2_100] {
            let part = whole[..length].to_vec();
            assert_eq!(seal(part, 0), Err(CompoundFileError::Damaged), "{length}");
        }
        let mut circle = whole;
        put_all(&mut circle, 3 * SECTOR, &[0]);
        assert_eq!(seal(circle, 0), Err(CompoundFileError::Damaged));
    }
}
