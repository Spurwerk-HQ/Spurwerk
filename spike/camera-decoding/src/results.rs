// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The measurements of a viewing run and their files: `summary.txt` and `presented.csv`.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use crate::camera::Health;
use crate::timing::Shown;

/// Receiver counts of one camera over the measured seconds and over the whole run.
pub struct CameraLine {
    pub received: u64,
    /// Access units skipped while a decoder waited for its first key frame.
    pub skipped_at_start: u64,
    /// Access units dropped later because the decoder was behind.
    pub dropped: u64,
    pub received_measured: u64,
    pub dropped_measured: u64,
    pub refused: u64,
    pub generations: u32,
    /// Seconds since start and reason of each loss.
    pub lost: Vec<(f64, &'static str)>,
}

/// One picture: camera, its three latencies, decode and convert time, in milliseconds.
struct Row {
    camera: usize,
    upload_ms: f64,
    present_ms: f64,
    gpu_ms: f64,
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

fn ms(from: Instant, to: Instant) -> f64 {
    to.saturating_duration_since(from).as_secs_f64() * 1e3
}

fn latency_line(s: &mut String, what: &str, v: &[f64]) {
    let _ = writeln!(
        s,
        "latency arrival->{what} ms: median {:.2}, p95 {:.2}, p99 {:.2}, max {:.2}",
        quantile(v, 0.5),
        quantile(v, 0.95),
        quantile(v, 0.99),
        v.last().copied().unwrap_or(f64::NAN)
    );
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

    pub fn add(&mut self, s: &Shown) {
        let a = s.upload.arrival;
        self.rows.push(Row {
            camera: s.upload.camera,
            upload_ms: ms(a, s.upload.uploaded),
            present_ms: ms(a, s.present_returned),
            gpu_ms: ms(a, s.gpu_done),
            decode_ms: f64::from(s.upload.decode_us) / 1e3,
            convert_ms: f64::from(s.upload.convert_us) / 1e3,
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
        let mut csv =
            String::from("camera,upload_ms,present_returned_ms,gpu_done_ms,decode_ms,convert_ms\n");
        for r in &self.rows {
            let _ = writeln!(
                csv,
                "{},{:.3},{:.3},{:.3},{:.3},{:.3}",
                r.camera + 1,
                r.upload_ms,
                r.present_ms,
                r.gpu_ms,
                r.decode_ms,
                r.convert_ms
            );
        }
        std::fs::write(dir.join("presented.csv"), csv)?;

        let secs = measured.as_secs_f64();
        let dec = sorted(self.rows.iter().map(|r| r.decode_ms));
        let conv = sorted(self.rows.iter().map(|r| r.convert_ms));
        let mut s = String::new();
        let _ = writeln!(s, "run: {}\n{}\n{}", self.name, header, self.adapter);
        let _ = writeln!(
            s,
            "build: rusty_h265 simd {}",
            if cfg!(feature = "h265-simd") {
                "on"
            } else {
                "off"
            }
        );
        let _ = writeln!(
            s,
            "measured: pictures that arrived in {secs:.1} s after warm-up, {} shown",
            dec.len()
        );
        latency_line(
            &mut s,
            "upload",
            &sorted(self.rows.iter().map(|r| r.upload_ms)),
        );
        latency_line(
            &mut s,
            "present-returned",
            &sorted(self.rows.iter().map(|r| r.present_ms)),
        );
        latency_line(
            &mut s,
            "gpu-done",
            &sorted(self.rows.iter().map(|r| r.gpu_ms)),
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
                "camera {}: presented {shown} ({:.2} fps), measured: received {} dropped {}; whole run: received {} skipped at start {} dropped {}; refused {}, generations {}, lost {:?}",
                i + 1,
                shown as f64 / secs,
                c.received_measured,
                c.dropped_measured,
                c.received,
                c.skipped_at_start,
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
