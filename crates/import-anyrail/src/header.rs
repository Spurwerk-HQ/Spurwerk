// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The first and the last bytes of a plan file, around its objects.

use spwk_ports_interchange::api::ImportError;

use crate::byte_reader::ByteReader;
use crate::byte_reader::Read;
use crate::byte_reader::Word;

/// How every archive starts, after the length of this text.
const SIGNATURE: &[u8] = b"serialization::archive";
/// The program whose plans are read.
const PROGRAM: &str = "AnyRail";
/// How many bytes four types of number take on the computer that wrote the file, then a number
/// that tells the order of the bytes.
const NUMBERS: &[u8] = &[4, 4, 4, 8, 1, 0, 0, 0];

/// The versions of the archive that are read.
const VERSIONS: [u8; 10] = [4, 5, 7, 9, 10, 12, 13, 15, 16, 17];
/// The last version that writes the version of a class in one byte.
const LAST_SHORT: u8 = 7;
/// The last version that writes a version for the members of a list of numbers.
const LAST_EARLY: u8 = 5;

/// The version of the archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Library(u8);

impl Library {
    /// Whether the version of a class takes one byte.
    pub(crate) const fn has_short_versions(self) -> bool {
        self.0 <= LAST_SHORT
    }

    /// Whether a list of numbers tells the version of its members as other lists do.
    pub(crate) const fn is_early(self) -> bool {
        self.0 <= LAST_EARLY
    }
}

/// Reads what stands before the objects.
pub(crate) fn read(file: &[u8]) -> Read<(Library, ByteReader<'_>)> {
    let word = [Word::Eight, Word::Four]
        .into_iter()
        .find(|word| starts(file, *word))
        .ok_or(ImportError::OtherKind)?;
    let mut bytes = ByteReader::new(file, word);
    bytes.count()?;
    bytes.bytes(SIGNATURE.len())?;
    let version = bytes.u8()?;
    // Version 7 comes with and without a second byte.
    if version > LAST_SHORT || (version == LAST_SHORT && bytes.rest().starts_with(&[0])) {
        bytes.bytes(1)?;
    }
    if !VERSIONS.contains(&version) {
        return Err(ImportError::OtherVersion(version.to_string()));
    }
    if bytes.bytes(NUMBERS.len())? != NUMBERS {
        return Err(ImportError::Damaged);
    }
    if bytes.text()? != PROGRAM {
        return Err(ImportError::OtherKind);
    }
    Ok((Library(version), bytes))
}

/// Whether a file starts with the signature after a length of `word`.
fn starts(file: &[u8], word: Word) -> bool {
    let Some((length, rest)) = file.split_at_checked(word.bytes()) else {
        return false;
    };
    let mut expected = SIGNATURE.len().to_le_bytes().into_iter();
    length.iter().all(|byte| expected.next() == Some(*byte)) && rest.starts_with(SIGNATURE)
}

/// Checks what stands behind the objects: nothing, or a number in hexadecimal digits.
pub(crate) fn end(bytes: ByteReader<'_>) -> Read<()> {
    const DIGITS_OF_BYTE: usize = 2;
    let digits = bytes.rest();
    let is_number = digits.len() == DIGITS_OF_BYTE * bytes.word().bytes()
        && digits.iter().all(u8::is_ascii_hexdigit);
    (digits.is_empty() || is_number)
        .then_some(())
        .ok_or(ImportError::Damaged)
}
