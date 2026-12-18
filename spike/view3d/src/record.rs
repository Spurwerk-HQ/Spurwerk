// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Frame times of a scripted run, written as CSV with a summary against 60 and 30 frames per
//! second, since R-NF-21 has no value yet (O-52).

use std::fmt::Write as _;
use std::path::Path;

/// Frame budgets of 60 and 30 frames per second.
const BUDGETS_MS: [f64; 2] = [1000.0 / 60.0, 1000.0 / 30.0];

/// What one frame drew.
#[derive(Clone, Copy, Default)]
pub struct FrameStats {
    pub chunks: usize,
    pub draws: usize,
    pub triangles: usize,
    pub sleepers: usize,
    pub shadow_triangles: usize,
}

/// One measured frame.
pub struct FrameRecord {
    pub frame: u32,
    pub phase: &'static str,
    /// Wall time from the start of the previous frame to the start of this one.
    pub interval_ms: f64,
    /// Time spent in the app's `ui`, which includes culling and the draw list.
    pub ui_ms: f64,
    /// eframe's CPU time of the previous frame, without waiting for presentation.
    pub eframe_cpu_ms: Option<f64>,
    pub stats: FrameStats,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn sorted(values: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut v: Vec<f64> = values.collect();
    v.sort_by(f64::total_cmp);
    v
}

fn summary_line(out: &mut String, name: &str, records: &[&FrameRecord]) {
    let v = sorted(records.iter().map(|r| r.interval_ms));
    let cpu = sorted(records.iter().filter_map(|r| r.eframe_cpu_ms));
    let within = |budget: f64| {
        100.0 * v.iter().filter(|x| **x <= budget).count() as f64 / v.len().max(1) as f64
    };
    let p95 = percentile(&v, 95.0);
    let _ = writeln!(
        out,
        "{name:<8} frames {:>5}  p50 {:>6.2}  p95 {:>6.2} ({:>5.1} fps)  p99 {:>6.2}  max {:>7.2}  within 60 fps {:>6.2} %  within 30 fps {:>6.2} %  eframe cpu p95 {:>5.2}",
        v.len(),
        percentile(&v, 50.0),
        p95,
        1000.0 / p95,
        percentile(&v, 99.0),
        v.last().copied().unwrap_or(f64::NAN),
        within(BUDGETS_MS[0]),
        within(BUDGETS_MS[1]),
        percentile(&cpu, 95.0),
    );
}

/// Writes `frames.csv` and `summary.txt` into `dir` and returns the summary.
pub fn write(dir: &Path, header: &str, records: &[FrameRecord]) -> std::io::Result<String> {
    std::fs::create_dir_all(dir)?;
    let mut csv = String::from(
        "frame,phase,interval_ms,ui_ms,eframe_cpu_ms,chunks,draws,triangles,sleepers,shadow_triangles\n",
    );
    for r in records {
        let s = &r.stats;
        let _ = writeln!(
            csv,
            "{},{},{:.3},{:.3},{},{},{},{},{},{}",
            r.frame,
            r.phase,
            r.interval_ms,
            r.ui_ms,
            r.eframe_cpu_ms.map_or(String::new(), |c| format!("{c:.3}")),
            s.chunks,
            s.draws,
            s.triangles,
            s.sleepers,
            s.shadow_triangles,
        );
    }
    std::fs::write(dir.join("frames.csv"), csv)?;

    let mut out = String::from(header);
    let _ = writeln!(
        out,
        "\nFrame interval in ms; budgets {:.2} ms (60 fps) and {:.2} ms (30 fps)\n",
        BUDGETS_MS[0], BUDGETS_MS[1]
    );
    summary_line(&mut out, "all", &records.iter().collect::<Vec<_>>());
    let mut names: Vec<&str> = Vec::new();
    for r in records {
        if !names.contains(&r.phase) {
            names.push(r.phase);
        }
    }
    for name in names {
        let phase: Vec<&FrameRecord> = records.iter().filter(|r| r.phase == name).collect();
        summary_line(&mut out, name, &phase);
        let peak = |f: fn(&FrameStats) -> usize| phase.iter().map(|r| f(&r.stats)).max();
        let _ = writeln!(
            out,
            "         peak per frame: chunks {}, draws {}, triangles {}, sleepers {}, shadow triangles {}",
            peak(|s| s.chunks).unwrap_or(0),
            peak(|s| s.draws).unwrap_or(0),
            peak(|s| s.triangles).unwrap_or(0),
            peak(|s| s.sleepers).unwrap_or(0),
            peak(|s| s.shadow_triangles).unwrap_or(0),
        );
    }
    std::fs::write(dir.join("summary.txt"), &out)?;
    Ok(out)
}
