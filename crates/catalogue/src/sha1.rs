// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! SHA-1 (FIPS 180-4), which UUIDs of version 5 are computed with. It protects nothing here.

const BLOCK: usize = 64;
const LENGTH_FIELD: usize = 8;
const START: [u32; 5] = [
    0x6745_2301,
    0xefcd_ab89,
    0x98ba_dcfe,
    0x1032_5476,
    0xc3d2_e1f0,
];

/// The digest of `parts`, one after the other.
pub(crate) fn digest(parts: &[&[u8]]) -> [u8; 20] {
    let mut message = parts.concat();
    let bits = (message.len() as u64).wrapping_mul(8);
    message.push(0x80);
    let filled = message.len().next_multiple_of(BLOCK);
    let end = if filled - message.len() < LENGTH_FIELD {
        filled + BLOCK
    } else {
        filled
    };
    message.resize(end - LENGTH_FIELD, 0);
    message.extend(bits.to_be_bytes());

    let mut state = START;
    for block in message.as_chunks::<BLOCK>().0 {
        state = mixed(state, block);
    }
    let mut digest = [0; 20];
    for (bytes, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *bytes = word.to_be_bytes();
    }
    digest
}

#[expect(
    clippy::many_single_char_names,
    reason = "FIPS 180-4 names the words so"
)]
fn mixed(state: [u32; 5], block: &[u8; BLOCK]) -> [u32; 5] {
    // The last sixteen words of the schedule, the oldest first.
    let mut words = [0_u32; 16];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    let [mut a, mut b, mut c, mut d, mut e] = state;
    for round in 0..80 {
        let [
            word,
            _,
            second,
            _,
            _,
            _,
            _,
            _,
            eighth,
            _,
            _,
            _,
            _,
            thirteenth,
            _,
            _,
        ] = words;
        let (choice, constant) = match round {
            0..20 => ((b & c) | (!b & d), 0x5a82_7999),
            20..40 => (b ^ c ^ d, 0x6ed9_eba1),
            40..60 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
            _ => (b ^ c ^ d, 0xca62_c1d6_u32),
        };
        let next = a
            .rotate_left(5)
            .wrapping_add(choice)
            .wrapping_add(e)
            .wrapping_add(constant)
            .wrapping_add(word);
        (a, b, c, d, e) = (next, a, b.rotate_left(30), c, d);
        words.rotate_left(1);
        words[15] = (word ^ second ^ eighth ^ thirteenth).rotate_left(1);
    }
    let [first, second, third, fourth, fifth] = state;
    [
        first.wrapping_add(a),
        second.wrapping_add(b),
        third.wrapping_add(c),
        fourth.wrapping_add(d),
        fifth.wrapping_add(e),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hexadecimal(digest: [u8; 20]) -> String {
        digest.map(|byte| format!("{byte:02x}")).concat()
    }

    /// The examples that NIST publishes for FIPS 180-4.
    #[test]
    fn follows_the_published_examples() {
        for (message, expected) in [
            (&b""[..], "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
            (b"abc", "a9993e364706816aba3e25717850c26c9cd0d89d"),
            (
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "84983e441c3bd26ebaae4aa1f95129e5e54670f1",
            ),
        ] {
            assert_eq!(hexadecimal(digest(&[message])), expected);
        }
    }
}
