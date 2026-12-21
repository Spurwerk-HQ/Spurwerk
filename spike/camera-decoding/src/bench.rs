// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline decode benchmark: one thread decodes an elementary stream as fast as it can, so the
//! processor time per picture can be compared apart from the network and the view.
//!
//! The input is Annex B with an access unit delimiter before each access unit (H.264 NAL type 9,
//! H.265 NAL type 35), or concatenated JPEG pictures.

use std::time::Instant;

use crate::decode::Kind;
use crate::frame::Codec;

/// Splits an Annex B stream before each access unit delimiter.
fn access_units(data: &[u8], codec: Codec) -> Vec<&[u8]> {
    let is_aud = |header: u8| match codec {
        Codec::H264 => header & 0x1f == 9,
        Codec::H265 => (header >> 1) & 0x3f == 35,
        Codec::Jpeg => false,
    };
    // Parameter sets before the first delimiter belong to the first access unit.
    let mut starts = vec![0];
    let mut i = 4;
    while i + 4 < data.len() {
        if data[i..i + 3] == [0, 0, 1] && is_aud(data[i + 3]) {
            let start = if i > 0 && data[i - 1] == 0 { i - 1 } else { i };
            starts.push(start);
            i += 3;
        } else {
            i += 1;
        }
    }
    starts.push(data.len());
    starts.windows(2).map(|w| &data[w[0]..w[1]]).collect()
}

/// Decodes `file` `rounds` times and prints the wall time per access unit.
pub fn run(file: &str, codec: Codec, kind: Kind, rounds: u32) -> Result<(), String> {
    let data = std::fs::read(file).map_err(|e| e.to_string())?;
    let units = match codec {
        Codec::Jpeg => crate::mjpeg_server::split(&data)
            .into_iter()
            .map(|r| &data[r])
            .collect(),
        _ => access_units(&data, codec),
    };
    let mut times = Vec::with_capacity(units.len() * rounds as usize);
    let mut pictures = 0_u64;
    let start = Instant::now();
    for _ in 0..rounds {
        let mut decoder = kind.create();
        for (tag, unit) in (0_u64..).zip(&units) {
            let t0 = Instant::now();
            if let Some((_, convert)) = decoder.decode(unit, tag)? {
                let planes = convert();
                pictures += u64::from(planes.width > 0);
            }
            times.push(t0.elapsed().as_secs_f64() * 1e3);
        }
    }
    let wall = start.elapsed().as_secs_f64();
    times.sort_by(f64::total_cmp);
    let q = |p: f64| times[((times.len() as f64 * p).ceil() as usize).clamp(1, times.len()) - 1];
    println!(
        "bench {file}: {} access units x {rounds}, {pictures} pictures, wall {wall:.2} s, \
         per access unit ms: median {:.2}, p95 {:.2}, max {:.2}",
        units.len(),
        q(0.5),
        q(0.95),
        q(1.0)
    );
    Ok(())
}
