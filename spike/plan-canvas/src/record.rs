// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Frame times of a scripted run, written as CSV with a summary against R-NF-1.

use std::fmt::Write as _;
use std::path::Path;

use crate::view::FrameStats;

/// The R-NF-1 frame budget: 60 frames per second.
pub const BUDGET_MS: f64 = 1000.0 / 60.0;

/// One measured frame.
pub struct FrameRecord {
    pub frame: u32,
    pub phase: &'static str,
    pub scale: f64,
    pub lod: &'static str,
    /// Wall time from the start of the previous frame to the start of this one.
    pub interval_ms: f64,
    /// Time spent in the app's `ui`, which includes the canvas's CPU work.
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

fn summary_line(out: &mut String, name: &str, intervals: &[f64], ui: &[f64]) {
    let mut v = intervals.to_vec();
    v.sort_by(f64::total_cmp);
    let mut u = ui.to_vec();
    u.sort_by(f64::total_cmp);
    let within = v.iter().filter(|x| **x <= BUDGET_MS).count();
    let _ = writeln!(
        out,
        "{name:<14} frames {:>5}  p50 {:>6.2}  p95 {:>6.2}  p99 {:>6.2}  max {:>7.2}  within {:>6.2} %  ui p95 {:>6.2}",
        v.len(),
        percentile(&v, 50.0),
        percentile(&v, 95.0),
        percentile(&v, 99.0),
        v.last().copied().unwrap_or(f64::NAN),
        100.0 * within as f64 / v.len().max(1) as f64,
        percentile(&u, 95.0),
    );
}

/// Writes `frames.csv` and `summary.txt` into `dir` and returns the summary.
pub fn write(dir: &Path, header: &str, records: &[FrameRecord]) -> std::io::Result<String> {
    std::fs::create_dir_all(dir)?;
    let mut csv = String::from(
        "frame,phase,scale_dip_per_mm,lod,interval_ms,ui_ms,eframe_cpu_ms,tiles,indices,sleepers,labels,egui_shapes,hovered\n",
    );
    for r in records {
        let _ = writeln!(
            csv,
            "{},{},{:.5},{},{:.3},{:.3},{},{},{},{},{},{},{}",
            r.frame,
            r.phase,
            r.scale,
            r.lod,
            r.interval_ms,
            r.ui_ms,
            r.eframe_cpu_ms.map_or(String::new(), |c| format!("{c:.3}")),
            r.stats.tiles,
            r.stats.indices,
            r.stats.sleepers,
            r.stats.labels,
            r.stats.shapes,
            u8::from(r.stats.hovered),
        );
    }
    std::fs::write(dir.join("frames.csv"), csv)?;

    let mut out = String::from(header);
    let _ = writeln!(
        out,
        "\nFrame interval in ms; budget {BUDGET_MS:.2} ms (R-NF-1: 95 % within)\n"
    );
    let all: Vec<f64> = records.iter().map(|r| r.interval_ms).collect();
    let all_ui: Vec<f64> = records.iter().map(|r| r.ui_ms).collect();
    summary_line(&mut out, "all", &all, &all_ui);
    let mut names: Vec<&str> = Vec::new();
    for r in records {
        if !names.contains(&r.phase) {
            names.push(r.phase);
        }
    }
    for name in names {
        let pick = |f: fn(&FrameRecord) -> f64| -> Vec<f64> {
            records.iter().filter(|r| r.phase == name).map(f).collect()
        };
        summary_line(&mut out, name, &pick(|r| r.interval_ms), &pick(|r| r.ui_ms));
    }
    let max_tiles = records.iter().map(|r| r.stats.tiles).max().unwrap_or(0);
    let max_indices = records.iter().map(|r| r.stats.indices).max().unwrap_or(0);
    let max_sleepers = records.iter().map(|r| r.stats.sleepers).max().unwrap_or(0);
    let max_labels = records.iter().map(|r| r.stats.labels).max().unwrap_or(0);
    let max_shapes = records.iter().map(|r| r.stats.shapes).max().unwrap_or(0);
    let _ = writeln!(
        out,
        "\nPeak per frame: tiles {max_tiles}, line indices {max_indices}, sleepers {max_sleepers}, labels {max_labels}, egui track shapes {max_shapes}"
    );
    std::fs::write(dir.join("summary.txt"), &out)?;
    Ok(out)
}
