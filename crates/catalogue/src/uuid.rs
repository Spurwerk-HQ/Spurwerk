// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Universally unique identifiers (RFC 9562).

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

use crate::sha1;

/// Where the groups of a written UUID begin after a hyphen, counted in bytes (RFC 9562 §4).
const GROUPS: [usize; 4] = [4, 6, 8, 10];
const WRITTEN_LENGTH: usize = 36;

/// A UUID, written in lower-case letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Uuid([u8; 16]);

/// The text is no UUID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("not a UUID in lower-case letters")]
pub struct UuidError;

impl Uuid {
    /// The ID with these bytes.
    pub(crate) const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// The bytes of the ID.
    pub(crate) const fn bytes(self) -> [u8; 16] {
        self.0
    }

    /// An ID of version 4 from `random` bytes (RFC 9562 §5.4).
    pub(crate) const fn from_random(random: [u8; 16]) -> Self {
        Self::with_version(random, 4)
    }

    /// The ID of version 5 that belongs to `name` in `namespace` on every computer
    /// (RFC 9562 §5.5).
    pub(crate) fn named(namespace: Self, name: &str) -> Self {
        let digest = sha1::digest(&[&namespace.0, name.as_bytes()]);
        let mut bytes = [0; 16];
        for (byte, from) in bytes.iter_mut().zip(digest) {
            *byte = from;
        }
        Self::with_version(bytes, 5)
    }

    const fn with_version(mut bytes: [u8; 16], version: u8) -> Self {
        bytes[6] = (bytes[6] & 0x0f) | (version << 4);
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Self(bytes)
    }
}

impl Display for Uuid {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        for (index, byte) in self.0.iter().enumerate() {
            if GROUPS.contains(&index) {
                formatter.write_str("-")?;
            }
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl FromStr for Uuid {
    type Err = UuidError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.len() != WRITTEN_LENGTH {
            return Err(UuidError);
        }
        let mut digits = text.bytes().filter(|byte| *byte != b'-').map(value);
        let mut bytes = [0; 16];
        for byte in &mut bytes {
            let high = digits.next().flatten().ok_or(UuidError)?;
            let low = digits.next().flatten().ok_or(UuidError)?;
            *byte = high << 4 | low;
        }
        let id = Self(bytes);
        // Only the one way to write an ID is accepted, so that equal IDs have equal texts.
        if id.to_string() == text {
            Ok(id)
        } else {
            Err(UuidError)
        }
    }
}

const fn value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DNS: &str = "6ba7b810-9dad-11d1-80b4-00c04fd430c8";

    /// The example of RFC 9562, appendix A.4.
    #[test]
    fn a_name_has_the_same_id_everywhere() {
        let id = Uuid::named(DNS.parse().unwrap(), "www.example.com");
        assert_eq!(id.to_string(), "2ed6657d-e927-568b-95e1-2665a8aea6a2");
    }

    #[test]
    fn a_random_id_says_its_version_and_variant() {
        let id = Uuid::from_random([0xff; 16]);
        assert_eq!(id.to_string(), "ffffffff-ffff-4fff-bfff-ffffffffffff");
    }

    #[test]
    fn reads_only_what_it_writes() {
        let id: Uuid = DNS.parse().unwrap();
        assert_eq!(id.to_string(), DNS);
        for text in [
            "",
            "6ba7b810-9dad-11d1-80b4-00c04fd430c",
            "6BA7B810-9DAD-11D1-80B4-00C04FD430C8",
            "6ba7b8109dad11d180b400c04fd430c8----",
            "6ba7b810-9dad-11d1-80b4-00c04fd430g8",
        ] {
            assert_eq!(text.parse::<Uuid>(), Err(UuidError), "{text}");
        }
    }
}
