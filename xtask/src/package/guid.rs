// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! GUIDs, also called UUIDs, that depend only on what they name.

/// The parameters of the hash FNV-1a with 128 bits.
const OFFSET_BASIS: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

/// Version 8 and the variant of RFC 9562, which leave the other bits to the application.
const VERSION: u128 = 0x8 << 76;
const VERSION_MASK: u128 = 0xf << 76;
const VARIANT: u128 = 0b10 << 62;
const VARIANT_MASK: u128 = 0b11 << 62;

/// The GUID of `content` in braces, with capital letters as Windows Installer asks.
pub(super) fn of(content: &[u8]) -> String {
    format!("{{{}}}", uuid(content).to_uppercase())
}

/// The UUID of `content` as RFC 9562 writes it, with small letters.
pub(super) fn uuid(content: &[u8]) -> String {
    let hash = content.iter().fold(OFFSET_BASIS, |hash, byte| {
        (hash ^ u128::from(*byte)).wrapping_mul(PRIME)
    });
    let bits = (hash & !VERSION_MASK & !VARIANT_MASK) | VERSION | VARIANT;
    let digits = format!("{bits:032x}");
    let mut digits = digits.chars();
    let groups = [8, 4, 4, 4, 12].map(|length| digits.by_ref().take(length).collect::<String>());
    groups.join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_the_form_that_windows_installer_reads() {
        let guid = of(b"Spurwerk");
        let lengths: Vec<_> = guid
            .trim_matches(['{', '}'])
            .split('-')
            .map(str::len)
            .collect();
        assert_eq!(lengths, [8, 4, 4, 4, 12]);
        assert_eq!(guid.chars().nth(15), Some('8'));
        assert!(matches!(guid.chars().nth(20), Some('8' | '9' | 'A' | 'B')));
        assert_eq!(guid, guid.to_uppercase());
    }

    #[test]
    fn differs_with_the_content() {
        assert_eq!(of(b"a"), of(b"a"));
        assert_ne!(of(b"a"), of(b"b"));
    }
}
