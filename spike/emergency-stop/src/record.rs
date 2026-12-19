// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Trial records, written as CSV with a summary against the 50 ms budget of O-45.

use std::fmt::Write as _;
use std::path::Path;

use crate::clock::MS;

/// The latency budget of R-SAFE-11 and O-45, from any stop input to the wire.
pub const BUDGET_NS: u64 = 50 * MS;

/// What started a trial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A stop input on a thread of its own, such as a stop device.
    Input,
    /// The UI-thread watchdog after a missed heartbeat.
    UiWatchdog,
    /// The runtime watchdog after a missed heartbeat.
    RuntimeWatchdog,
}

impl Source {
    fn name(self) -> &'static str {
        match self {
            Source::Input => "input",
            Source::UiWatchdog => "ui-watchdog",
            Source::RuntimeWatchdog => "runtime-watchdog",
        }
    }
}

/// One connection in one trial; times are nanoseconds after the trial's input, 0 when absent.
#[derive(Clone, Debug)]
pub struct LinkTrial {
    pub link: &'static str,
    pub handed: u64,
    pub picked: u64,
    /// The first write of the locomotive stop returned.
    pub os: u64,
    /// The peer read the locomotive stop.
    pub loco_stop: u64,
    /// The peer read track power off.
    pub power_off: u64,
    pub confirmed: u64,
    pub lost: bool,
    pub writes: u64,
    pub frames_ahead: u64,
    pub drive_after_stop: u64,
    pub dropped: u64,
}

/// One stop from its input to every peer.
#[derive(Clone, Debug)]
pub struct Trial {
    pub n: u64,
    pub source: Source,
    /// The input's clock time, or for a watchdog the moment the heartbeat was overdue.
    pub at_ns: u64,
    /// The latch thread latched it, after the input.
    pub latched: u64,
    pub links: Vec<LinkTrial>,
}

fn after(t: u64, input: u64) -> u64 {
    if t == 0 {
        0
    } else {
        t.saturating_sub(input).max(1)
    }
}

impl LinkTrial {
    /// Builds a record from absolute clock times.
    #[expect(clippy::too_many_arguments, reason = "one record of a throwaway spike")]
    pub fn from_times(
        link: &'static str,
        input_ns: u64,
        times: [u64; 6],
        lost: bool,
        writes: u64,
        frames_ahead: u64,
        drive_after_stop: u64,
        dropped: u64,
    ) -> Self {
        let [handed, picked, os, loco_stop, power_off, confirmed] =
            times.map(|t| after(t, input_ns));
        Self {
            link,
            handed,
            picked,
            os,
            loco_stop,
            power_off,
            confirmed,
            lost,
            writes,
            frames_ahead,
            drive_after_stop,
            dropped,
        }
    }
}

fn us(ns: u64) -> String {
    if ns == 0 {
        String::new()
    } else {
        format!("{:.1}", ns as f64 / 1e3)
    }
}

fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn ms3(ns: u64) -> String {
    format!("{:.3}", ns as f64 / 1e6)
}

fn dist(values: &mut [u64]) -> String {
    values.sort_unstable();
    format!(
        "p50 {:>8}  p95 {:>8}  p99 {:>8}  max {:>8}",
        ms3(percentile(values, 50.0)),
        ms3(percentile(values, 95.0)),
        ms3(percentile(values, 99.0)),
        ms3(values.last().copied().unwrap_or(0)),
    )
}

/// The trial lines of `trials.csv`.
pub fn csv(trials: &[Trial]) -> String {
    let mut out = String::from(
        "trial,source,input_ms,link,latched_us,handed_us,picked_us,os_us,loco_stop_us,power_off_us,confirmed_us,lost,writes,frames_ahead,drive_after_stop,dropped\n",
    );
    for t in trials {
        for l in &t.links {
            let _ = writeln!(
                out,
                "{},{},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                t.n,
                t.source.name(),
                crate::clock::ms(t.at_ns),
                l.link,
                us(t.latched),
                us(l.handed),
                us(l.picked),
                us(l.os),
                us(l.loco_stop),
                us(l.power_off),
                us(l.confirmed),
                l.lost,
                l.writes,
                l.frames_ahead,
                l.drive_after_stop,
                l.dropped,
            );
        }
    }
    out
}

/// Summary lines per source and connection: milliseconds after the input.
pub fn summary(trials: &[Trial], links: &[&'static str]) -> String {
    let mut out = String::new();
    for source in [Source::Input, Source::UiWatchdog, Source::RuntimeWatchdog] {
        let ts: Vec<&Trial> = trials.iter().filter(|t| t.source == source).collect();
        if ts.is_empty() {
            continue;
        }
        let mut latched: Vec<u64> = ts.iter().map(|t| t.latched).collect();
        let _ = writeln!(out, "{} trials: {}", source.name(), ts.len());
        let _ = writeln!(
            out,
            "  latched after input (ms)        {}",
            dist(&mut latched)
        );
        for &name in links {
            let ls: Vec<&LinkTrial> = ts
                .iter()
                .flat_map(|t| t.links.iter())
                .filter(|l| l.link == name)
                .collect();
            let mut os: Vec<u64> = ls.iter().map(|l| l.os).filter(|v| *v != 0).collect();
            let mut loco: Vec<u64> = ls.iter().map(|l| l.loco_stop).filter(|v| *v != 0).collect();
            let mut power: Vec<u64> = ls.iter().map(|l| l.power_off).filter(|v| *v != 0).collect();
            let mut ahead: Vec<u64> = ls.iter().map(|l| l.frames_ahead).collect();
            let missed = ls.iter().filter(|l| l.loco_stop == 0).count();
            let within = ls
                .iter()
                .filter(|l| l.loco_stop != 0 && l.loco_stop <= BUDGET_NS)
                .count();
            let lost = ls.iter().filter(|l| l.lost).count();
            let after_stop: u64 = ls.iter().map(|l| l.drive_after_stop).sum();
            let repeats: u64 = ls.iter().map(|l| l.writes.saturating_sub(1)).sum();
            let wrong_order = ls
                .iter()
                .filter(|l| l.loco_stop != 0 && l.power_off != 0 && l.power_off < l.loco_stop)
                .count();
            let _ = writeln!(out, "  {name}");
            let _ = writeln!(out, "    stop written to the OS (ms)   {}", dist(&mut os));
            let _ = writeln!(out, "    locomotive stop at peer (ms)  {}", dist(&mut loco));
            let _ = writeln!(
                out,
                "    power off at peer (ms)        {}",
                dist(&mut power)
            );
            ahead.sort_unstable();
            let _ = writeln!(
                out,
                "    within 50 ms {within}/{}; not arrived {missed}; lost {lost}; repeats {repeats}; drive frames after the stop {after_stop}; power off before locomotive stop {wrong_order}; frames ahead p50 {} p95 {} max {}",
                ls.len(),
                percentile(&ahead, 50.0),
                percentile(&ahead, 95.0),
                ahead.last().copied().unwrap_or(0),
            );
        }
    }
    out
}

/// Writes `trials.csv`, `heartbeats.csv` and `summary.txt` into `dir`.
pub fn write(
    dir: &Path,
    header: &str,
    trials: &[Trial],
    tail: &str,
    heartbeats_csv: &str,
) -> std::io::Result<String> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("trials.csv"), csv(trials))?;
    std::fs::write(dir.join("heartbeats.csv"), heartbeats_csv)?;
    let links: Vec<&'static str> = trials
        .first()
        .map(|t| t.links.iter().map(|l| l.link).collect())
        .unwrap_or_default();
    let text = format!("{header}\n{}\n{tail}", summary(trials, &links));
    std::fs::write(dir.join("summary.txt"), &text)?;
    Ok(text)
}
