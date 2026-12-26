// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A small `TrueType` font of a hostile author.

/// The only character of [`growing_font`].
pub const GROWING_LETTER: char = '\u{10d0}';

/// The width and height of a glyph, and the units per font size.
const SIDE: i16 = 500;
const UNITS: u16 = 1000;
/// The sizes of the header, of an entry of the table directory and of a flag for a point.
const HEADER: usize = 12;
const ENTRY: usize = 16;
const ON_CURVE: u8 = 1;

/// A font with a square for [`GROWING_LETTER`], whose program for small sizes makes the square
/// more than 65,000 pixels high at every size.
#[must_use]
pub fn growing_font() -> Vec<u8> {
    let mut program = vec![0x00]; // SVTCA[y]: along y
    program.extend([0xb0, 1]); // PUSHB: point 1
    program.push(0xb9); // PUSHW: two factors in 1/64
    program.extend(words(&[i16::MAX, 8200]));
    program.extend([0x63, 0x48]); // MUL, SCFS: move the point there
    let glyphs = [square(&[]), square(&program)];

    let glyph_count = i16::try_from(glyphs.len()).unwrap_or(i16::MAX);
    let mut places = vec![0_u32];
    for glyph in &glyphs {
        places.push(places.last().copied().unwrap_or_default() + length(glyph));
    }
    let letter = u32::from(GROWING_LETTER);
    let last_glyph = 1;
    let head = [
        longs(&[0x0001_0000, 0x0001_0000, 0, 0x5f0f_3cf5]),
        [0_u16, UNITS].map(u16::to_be_bytes).concat(),
        vec![0; 16], // two dates
        words(&[0, 0, SIDE, SIDE, 0, 8, 2, 1, 0]),
    ];
    let mut line = [0; 16];
    line[..3].copy_from_slice(&[800, -200, 0]);
    line[3] = SIDE;
    line[15] = 1; // glyphs with a width of their own
    let limits = [glyph_count, 4, 1, 4, 1, 2, 16, 16, 16, 0, 64, 256, 0, 0];
    font(&[
        // One table of character ranges, for Windows and all of Unicode.
        (
            b"cmap",
            [
                words(&[0, 1, 3, 10, 0, 12, 12, 0, 0, 28, 0, 0, 0, 1]),
                longs(&[letter, letter, last_glyph]),
            ]
            .concat(),
        ),
        (b"glyf", glyphs.concat()),
        (b"head", head.concat()),
        (b"hhea", [longs(&[0x0001_0000]), words(&line)].concat()),
        (b"hmtx", words(&[SIDE, 0, 0])),
        (b"loca", longs(&places)),
        (b"maxp", [longs(&[0x0001_0000]), words(&limits)].concat()),
    ])
}

/// A square with a program for small sizes.
fn square(program: &[u8]) -> Vec<u8> {
    let program_length = i16::try_from(program.len()).unwrap_or(i16::MAX);
    let mut glyph = [
        words(&[1, 0, 0, SIDE, SIDE, 3, program_length]),
        program.to_vec(),
        vec![ON_CURVE; 4],
        words(&[0, SIDE, 0, -SIDE, 0, 0, SIDE, 0]),
    ]
    .concat();
    fill_up(&mut glyph);
    glyph
}

/// The file of a font with `tables`, which are in the order of their names.
fn font(tables: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let count = i16::try_from(tables.len()).unwrap_or(i16::MAX);
    let mut directory = longs(&[0x0001_0000]);
    directory.extend(words(&[count, 64, 2, 48]));
    let mut content = Vec::new();
    for (name, table) in tables {
        let place = u32::try_from(HEADER + ENTRY * tables.len()).unwrap_or(u32::MAX);
        directory.extend(*name);
        directory.extend(longs(&[0, place + length(&content), length(table)]));
        content.extend(table);
        fill_up(&mut content);
    }
    [directory, content].concat()
}

/// Adds zeros up to the next place where a table or glyph may begin.
fn fill_up(data: &mut Vec<u8>) {
    data.resize(data.len().next_multiple_of(4), 0);
}

fn length(data: &[u8]) -> u32 {
    u32::try_from(data.len()).unwrap_or(u32::MAX)
}

fn words(values: &[i16]) -> Vec<u8> {
    values.iter().copied().flat_map(i16::to_be_bytes).collect()
}

fn longs(values: &[u32]) -> Vec<u8> {
    values.iter().copied().flat_map(u32::to_be_bytes).collect()
}
