// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks two ways to make `rusty_h265` return each picture at once, an end-of-sequence NAL unit and a
//! cut-off slice after every access unit: whether they leave every sample and the order unchanged.

use std::hash::{DefaultHasher, Hash, Hasher};

fn units(data: &[u8]) -> Vec<&[u8]> {
    let mut starts: Vec<usize> = (1..data.len().saturating_sub(4))
        .filter(|&i| data[i..i + 3] == [0, 0, 1] && (data[i + 3] >> 1) & 0x3f == 35)
        .collect();
    starts[0] = 0;
    starts.push(data.len());
    starts.windows(2).map(|w| &data[w[0]..w[1]]).collect()
}

/// Returns per picture the access unit after which it came out, its time stamp and its hash.
fn decode(units: &[&[u8]], end: Option<&[u8]>) -> Vec<(usize, Option<i64>, u64)> {
    let mut d = rusty_h265::Decoder::new();
    let mut out = Vec::new();
    for (i, unit) in units.iter().enumerate() {
        d.push_annexb(unit, i64::try_from(i).ok())
            .expect("access unit");
        if let Some(nal) = end {
            let _rejected = d.push_nal(nal, None);
        }
        if end.is_none() && i + 1 == units.len() {
            d.flush();
        }
        while let Ok(f) = d.next_frame() {
            let mut h = DefaultHasher::new();
            for p in &f.picture.planes {
                p.data.hash(&mut h);
            }
            out.push((i, f.pts, h.finish()));
        }
    }
    out
}

fn main() {
    for file in std::env::args().skip(1) {
        let data = std::fs::read(&file).expect("stream");
        let units = units(&data);
        let plain = decode(&units, None);
        let late = |v: &[(usize, Option<i64>, u64)]| {
            v.iter()
                .filter(|(i, p, _)| i64::try_from(*i).ok() != *p)
                .count()
        };
        for (name, nal) in [
            ("EOS", &[0x48, 0x01][..]),
            ("cut slice", &[0x02, 0x01, 0x80][..]),
        ] {
            let eos = decode(&units, Some(nal));
            let same = plain.len() == eos.len()
                && plain
                    .iter()
                    .zip(&eos)
                    .all(|(a, b)| (a.1, a.2) == (b.1, b.2));
            println!(
                "{file}: {} access units; pictures {} / with {name} {}; returned late {} / {}; identical {same}",
                units.len(),
                plain.len(),
                eos.len(),
                late(&plain),
                late(&eos)
            );
        }
    }
}
