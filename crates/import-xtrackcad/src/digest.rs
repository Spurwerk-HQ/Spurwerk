// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! SHA-256 (FIPS 180-4), which names the version of an imported file. It protects nothing here.

const BLOCK: usize = 64;
const LENGTH_FIELD: usize = 8;
const ROUNDS: usize = 64;

const PRIMES: [u128; ROUNDS] = primes();
/// The first 32 bits of the fractional parts of the cube roots of the first 64 primes (§4.2.2).
#[expect(
    clippy::indexing_slicing,
    reason = "an index beyond the end of a constant does not compile"
)]
const CONSTANTS: [u32; ROUNDS] = {
    let mut constants = [0; ROUNDS];
    let mut index = 0;
    while index < ROUNDS {
        constants[index] = root_fraction(PRIMES[index], 3);
        index += 1;
    }
    constants
};
/// The same of the square roots of the first eight primes (§5.3.3).
#[expect(
    clippy::indexing_slicing,
    reason = "an index beyond the end of a constant does not compile"
)]
const START: [u32; 8] = {
    let mut start = [0; 8];
    let mut index = 0;
    while index < start.len() {
        start[index] = root_fraction(PRIMES[index], 2);
        index += 1;
    }
    start
};

#[expect(
    clippy::indexing_slicing,
    reason = "an index beyond the end of a constant does not compile"
)]
const fn primes() -> [u128; ROUNDS] {
    let mut primes = [0; ROUNDS];
    let mut found = 0;
    let mut candidate = 2_u128;
    while found < ROUNDS {
        let mut index = 0;
        while index < found && !candidate.is_multiple_of(primes[index]) {
            index += 1;
        }
        if index == found {
            primes[found] = candidate;
            found += 1;
        }
        candidate += 1;
    }
    primes
}

/// The first 32 bits after the point of the root of `value` with this degree.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the bits before the point are cut off on purpose"
)]
const fn root_fraction(value: u128, degree: u32) -> u32 {
    let scaled = value << (32 * degree);
    let mut root = 0_u128;
    let mut bit = 1 << 36;
    while bit > 0 {
        if (root | bit).pow(degree) <= scaled {
            root |= bit;
        }
        bit >>= 1;
    }
    root as u32
}

/// The digest of `message` in hexadecimal digits.
pub(crate) fn hexadecimal(message: &[u8]) -> String {
    let (blocks, rest) = message.as_chunks::<BLOCK>();
    let mut end = rest.to_vec();
    end.push(0x80);
    let length = (end.len() + LENGTH_FIELD).next_multiple_of(BLOCK);
    end.resize(length - LENGTH_FIELD, 0);
    end.extend((message.len() as u64).wrapping_mul(8).to_be_bytes());

    let blocks = blocks.iter().chain(end.as_chunks::<BLOCK>().0);
    let state = blocks.fold(START, mixed);
    state.map(|word| format!("{word:08x}")).concat()
}

/// The state after `block` (§6.2.2).
fn mixed(state: [u32; 8], block: &[u8; BLOCK]) -> [u32; 8] {
    // The last sixteen words of the schedule, the oldest first.
    let mut words = [0_u32; 16];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    let mut now = state;
    for constant in CONSTANTS {
        let [word, second, .., tenth, _, _, _, _, fifteenth, _] = words;
        now = turned(now, constant.wrapping_add(word));
        let small = second.rotate_right(7) ^ second.rotate_right(18) ^ (second >> 3);
        let large = fifteenth.rotate_right(17) ^ fifteenth.rotate_right(19) ^ (fifteenth >> 10);
        words.rotate_left(1);
        words[15] = word
            .wrapping_add(small)
            .wrapping_add(tenth)
            .wrapping_add(large);
    }
    for (word, before) in now.iter_mut().zip(state) {
        *word = word.wrapping_add(before);
    }
    now
}

#[expect(
    clippy::many_single_char_names,
    reason = "FIPS 180-4 names the words so"
)]
const fn turned([a, b, c, d, e, f, g, h]: [u32; 8], word: u32) -> [u32; 8] {
    let first = h
        .wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25))
        .wrapping_add((e & f) ^ (!e & g))
        .wrapping_add(word);
    let second = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22))
        .wrapping_add((a & b) ^ (a & c) ^ (b & c));
    [
        first.wrapping_add(second),
        a,
        b,
        c,
        d.wrapping_add(first),
        e,
        f,
        g,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The examples that NIST publishes for FIPS 180-4.
    #[test]
    fn follows_the_published_examples() {
        for (message, expected) in [
            (
                "",
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                "abc",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
        ] {
            assert_eq!(hexadecimal(message.as_bytes()), expected);
        }
    }
}
