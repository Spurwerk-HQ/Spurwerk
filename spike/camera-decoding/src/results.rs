// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The measurements of a viewing run and their files: `summary.txt` and `presented.csv`.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::camera::Health;
use crate::view::Presented;

/// What the view knows about a camera at the end of a run.
pub struct CameraLine {
    pub received: u64,
    pub dropped: u64,
    pub refused: u64,
    pub generations: u32,
    /// Seconds since start and reason of each loss.
    pub lost: Vec<(f64, &'static str)>,
}

/// One presented picture: camera, latency, decode and convert time in milliseconds.
struct Row {
    camera: usize,
    latency_ms: f64,
    decode_ms: f64,
    convert_ms: f64,
}

/// The measurements of a run.
pub struct Run {
    name: String,
    adapter: String,
    rows: Vec<Row>,
    decode_errors: u64,
    superseded_in_decoder: u64,
    pub superseded_in_view: u64,
}

/// The `q` quantile of sorted values, nearest rank.
fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let rank = (q * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn sorted(v: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut v: Vec<f64> = v.collect();
    v.sort_by(f64::total_cmp);
    v
}

impl Run {
    pub fn new(name: &str, adapter: String) -> Self {
        Self {
            name: name.to_owned(),
            adapter,
            rows: Vec::new(),
            decode_errors: 0,
            superseded_in_decoder: 0,
            superseded_in_view: 0,
        }
    }

    pub fn add(&mut self, p: &Presented) {
        self.rows.push(Row {
            camera: p.camera,
            latency_ms: (p.presented - p.arrival).as_secs_f64() * 1e3,
            decode_ms: f64::from(p.decode_us) / 1e3,
            convert_ms: f64::from(p.convert_us) / 1e3,
        });
    }

    pub fn add_health(&mut self, h: &Health) {
        self.decode_errors += h.decode_errors.swap(0, Ordering::Relaxed);
        self.superseded_in_decoder += h.superseded.swap(0, Ordering::Relaxed);
    }

    /// Writes `summary.txt` and `presented.csv` into `out/<name>`.
    pub fn write(
        &self,
        out: &Path,
        header: &str,
        cameras: &[CameraLine],
        measured: Duration,
    ) -> std::io::Result<()> {
        let dir = out.join(&self.name);
        std::fs::create_dir_all(&dir)?;
        let mut csv = String::from("camera,latency_ms,decode_ms,convert_ms\n");
        for r in &self.rows {
            let _ = writeln!(
                csv,
                "{},{:.3},{:.3},{:.3}",
                r.camera + 1,
                r.latency_ms,
                r.decode_ms,
                r.convert_ms
            );
        }
        std::fs::write(dir.join("presented.csv"), csv)?;

        let secs = measured.as_secs_f64();
        let lat = sorted(self.rows.iter().map(|r| r.latency_ms));
        let dec = sorted(self.rows.iter().map(|r| r.decode_ms));
        let conv = sorted(self.rows.iter().map(|r| r.convert_ms));
        let mut s = String::new();
        let _ = writeln!(s, "run: {}\n{}\n{}", self.name, header, self.adapter);
        let _ = writeln!(
            s,
            "measured: {secs:.1} s after warm-up, {} pictures presented",
            lat.len()
        );
        let _ = writeln!(
            s,
            "latency arrival->upload ms: median {:.2}, p95 {:.2}, p99 {:.2}, max {:.2}",
            quantile(&lat, 0.5),
            quantile(&lat, 0.95),
            quantile(&lat, 0.99),
            lat.last().copied().unwrap_or(f64::NAN)
        );
        let _ = writeln!(
            s,
            "decode ms: median {:.2}, p95 {:.2}, max {:.2}; convert ms: median {:.2}, p95 {:.2}",
            quantile(&dec, 0.5),
            quantile(&dec, 0.95),
            dec.last().copied().unwrap_or(f64::NAN),
            quantile(&conv, 0.5),
            quantile(&conv, 0.95)
        );
        let _ = writeln!(
            s,
            "decode errors {}, decoded but superseded in decoder queue {}, superseded in view {}",
            self.decode_errors, self.superseded_in_decoder, self.superseded_in_view
        );
        for (i, c) in cameras.iter().enumerate() {
            let shown = self.rows.iter().filter(|r| r.camera == i).count();
            let _ = writeln!(
                s,
                "camera {}: presented {shown} ({:.2} fps), received {} (whole run), dropped before decoder {}, refused {}, generations {}, lost {:?}",
                i + 1,
                shown as f64 / secs,
                c.received,
                c.dropped,
                c.refused,
                c.generations,
                c.lost
            );
        }
        std::fs::write(dir.join("summary.txt"), &s)?;
        print!("{s}");
        Ok(())
    }
}
