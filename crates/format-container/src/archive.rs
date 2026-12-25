// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The archive profile: stored entries, one after the other, and nothing else.
//!
//! Every field of such an archive follows from the names and the contents of its entries. The
//! reader therefore takes the entries out and compares the file with the one the writer makes of
//! them. ZIP64 never occurs, because the bounds lie below the counts and sizes that need it.

use std::collections::BTreeSet;

use spwk_ports_storage::api::ReadError;
use spwk_shared_kernel::api::crc32;

use crate::limits;

const LOCAL_HEADER: [u8; 4] = *b"PK\x03\x04";
const CENTRAL_HEADER: [u8; 4] = *b"PK\x01\x02";
const END_RECORD: [u8; 4] = *b"PK\x05\x06";
/// Version 2.0 of the specification, which this set of features needs (APPNOTE.TXT §4.4.3.2).
const VERSION: u16 = 20;
/// Bit 11: the name is UTF-8 (APPNOTE.TXT §4.4.4).
const FLAGS: u16 = 1 << 11;
const STORED: u16 = 0;
/// 00:00 on 1980-01-01 in the format of MS-DOS.
const TIME: u16 = 0;
const DATE: u16 = (1 << 5) | 1;
/// Where the fields that the reader uses lie behind the signature of a local header.
const COMMON_FIELDS: usize = 26;

/// One entry of an archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    /// The name.
    pub name: &'a str,
    /// The content.
    pub content: &'a [u8],
    /// Whether the content has the checksum that the archive names. The writer ignores it.
    pub is_intact: bool,
}

impl<'a> Entry<'a> {
    /// An entry to write.
    #[must_use]
    pub const fn new(name: &'a str, content: &'a [u8]) -> Self {
        Self {
            name,
            content,
            is_intact: true,
        }
    }
}

/// The archive of `entries`, or `None` if it would break a bound.
#[must_use]
pub fn write(entries: &[Entry<'_>]) -> Option<Vec<u8>> {
    let checksums: Vec<u32> = entries.iter().map(|entry| crc32(entry.content)).collect();
    assemble(entries, &checksums)
}

fn assemble(entries: &[Entry<'_>], checksums: &[u32]) -> Option<Vec<u8>> {
    if entries.len() > limits::ENTRIES {
        return None;
    }
    let mut archive = Vec::new();
    let mut directory = Vec::new();
    for (entry, checksum) in entries.iter().zip(checksums) {
        let offset = u32::try_from(archive.len()).ok()?;
        let common = common_fields(entry, *checksum)?;
        archive.extend(LOCAL_HEADER);
        archive.extend(&common);
        archive.extend(entry.name.as_bytes());
        archive.extend(entry.content);

        directory.extend(CENTRAL_HEADER);
        directory.extend(VERSION.to_le_bytes());
        directory.extend(&common);
        // No comment, the first disk and no attributes.
        directory.extend([0; 10]);
        directory.extend(offset.to_le_bytes());
        directory.extend(entry.name.as_bytes());
        if archive.len() + directory.len() > limits::FILE {
            return None;
        }
    }
    let count = u16::try_from(entries.len()).ok()?;
    let directory_size = u32::try_from(directory.len()).ok()?;
    let directory_offset = u32::try_from(archive.len()).ok()?;
    archive.extend(directory);
    archive.extend(END_RECORD);
    // This is the only disk.
    archive.extend([0; 4]);
    archive.extend(count.to_le_bytes());
    archive.extend(count.to_le_bytes());
    archive.extend(directory_size.to_le_bytes());
    archive.extend(directory_offset.to_le_bytes());
    // No comment.
    archive.extend([0; 2]);
    (archive.len() <= limits::FILE).then_some(archive)
}

/// The fields that the local and the central header share.
fn common_fields(entry: &Entry<'_>, checksum: u32) -> Option<Vec<u8>> {
    let size = u32::try_from(entry.content.len()).ok()?.to_le_bytes();
    let name = u16::try_from(entry.name.len()).ok()?.to_le_bytes();
    let mut fields = Vec::with_capacity(COMMON_FIELDS);
    for field in [VERSION, FLAGS, STORED, TIME, DATE] {
        fields.extend(field.to_le_bytes());
    }
    fields.extend(checksum.to_le_bytes());
    // The compressed and the uncompressed size of a stored entry are the same.
    fields.extend(size);
    fields.extend(size);
    fields.extend(name);
    // No extra field.
    fields.extend([0; 2]);
    Some(fields)
}

/// The entries of an archive that keeps the profile.
///
/// An entry whose content does not have its checksum is returned as damaged.
///
/// # Errors
///
/// The error says which rule of the profile the archive breaks.
pub fn read(archive: &[u8]) -> Result<Vec<Entry<'_>>, ReadError> {
    if archive.len() > limits::FILE {
        return Err(ReadError::TooLarge);
    }
    if !archive.starts_with(&LOCAL_HEADER) {
        return Err(ReadError::NotThisKind);
    }
    let mut entries = Vec::new();
    let mut checksums = Vec::new();
    let mut rest = archive;
    while let Some(entry) = rest.strip_prefix(&LOCAL_HEADER) {
        if entries.len() == limits::ENTRIES {
            return Err(ReadError::TooLarge);
        }
        let (entry, checksum, after) = first_entry(entry)?;
        entries.push(entry);
        checksums.push(checksum);
        rest = after;
    }
    let mut names = BTreeSet::new();
    if !entries.iter().all(|entry| names.insert(entry.name)) {
        return Err(ReadError::Refused("two entries have the same name"));
    }
    if assemble(&entries, &checksums).as_deref() != Some(archive) {
        return Err(ReadError::Refused("the archive breaks its profile"));
    }
    Ok(entries)
}

fn first_entry(bytes: &[u8]) -> Result<(Entry<'_>, u32, &[u8]), ReadError> {
    let (fields, rest) = bytes
        .split_first_chunk::<COMMON_FIELDS>()
        .ok_or(ReadError::NotThisKind)?;
    // The version, the flags, the method, the time and the date come before.
    let [
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        c0,
        c1,
        c2,
        c3,
        s0,
        s1,
        s2,
        s3,
        _,
        _,
        _,
        _,
        n0,
        n1,
        _,
        _,
    ] = *fields;
    let checksum = u32::from_le_bytes([c0, c1, c2, c3]);
    let size = u32::from_le_bytes([s0, s1, s2, s3]);
    let size = usize::try_from(size).or(Err(ReadError::TooLarge))?;
    let name_length = usize::from(u16::from_le_bytes([n0, n1]));
    if name_length > limits::NAME {
        return Err(ReadError::TooLarge);
    }
    let (name, rest) = rest
        .split_at_checked(name_length)
        .ok_or(ReadError::NotThisKind)?;
    let (content, rest) = rest.split_at_checked(size).ok_or(ReadError::NotThisKind)?;
    let name = str::from_utf8(name)
        .ok()
        .filter(|name| is_plain(name))
        .ok_or(ReadError::Refused("an entry has a forbidden name"))?;
    let entry = Entry {
        name,
        content,
        is_intact: crc32(content) == checksum,
    };
    Ok((entry, checksum, rest))
}

/// Whether a name is relative, stays in its archive and means the same on every platform.
fn is_plain(name: &str) -> bool {
    let is_forbidden = |letter: char| letter.is_control() || matches!(letter, '\\' | ':');
    !name.contains(is_forbidden) && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        write(&[
            Entry::new("a.json", b"{}"),
            Entry::new("ä/b", b"PK\x03\x04"),
        ])
        .unwrap()
    }

    #[test]
    fn gives_back_what_was_written() {
        let archive = sample();
        let entries = read(&archive).unwrap();
        assert_eq!(
            entries,
            [
                Entry::new("a.json", b"{}"),
                Entry::new("ä/b", b"PK\x03\x04")
            ]
        );
    }

    #[test]
    fn a_changed_content_is_damaged_and_any_other_change_refused() {
        let archive = sample();
        let first = 30 + "a.json".len();
        let second = first + 2 + 30 + "ä/b".len();
        for place in 0..archive.len() {
            let mut changed = archive.clone();
            changed[place] ^= 0x10;
            let is_content =
                (first..first + 2).contains(&place) || (second..second + 4).contains(&place);
            match read(&changed) {
                Ok(entries) => {
                    assert!(is_content, "{place}");
                    assert!(entries.iter().any(|entry| !entry.is_intact));
                }
                Err(_) => assert!(!is_content, "{place}"),
            }
        }
    }

    #[test]
    fn refuses_names_that_leave_the_archive_or_repeat() {
        for name in [
            "", "/a", "a/", "a//b", "../a", "a/./b", "a\\b", "C:a", "a\n",
        ] {
            let archive = write(&[Entry::new(name, b"")]).unwrap();
            let refused = ReadError::Refused("an entry has a forbidden name");
            assert_eq!(read(&archive), Err(refused), "{name}");
        }
        let twice = write(&[Entry::new("a", b""), Entry::new("a", b"")]).unwrap();
        assert!(matches!(read(&twice), Err(ReadError::Refused(_))));
    }

    #[test]
    fn more_entries_than_allowed_are_neither_written_nor_read() {
        let names: Vec<String> = (0..=limits::ENTRIES).map(|name| name.to_string()).collect();
        let entries: Vec<_> = names.iter().map(|name| Entry::new(name, b"")).collect();
        assert_eq!(write(&entries), None);
        assert!(write(&entries[1..]).is_some());
        let local = |entry: &Entry<'_>| {
            let mut bytes = LOCAL_HEADER.to_vec();
            bytes.extend(common_fields(entry, 0).unwrap());
            bytes.extend(entry.name.as_bytes());
            bytes
        };
        let many: Vec<u8> = entries.iter().flat_map(local).collect();
        assert_eq!(read(&many), Err(ReadError::TooLarge));
    }
}
