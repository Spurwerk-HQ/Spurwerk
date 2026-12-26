// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The intervals between the frames in numbers.

use std::fmt;

/// 60 frames per second, in milliseconds per frame (R-NF-1).
const BUDGET: f64 = 1_000.0 / 60.0;

/// The interval before each frame, in milliseconds, by the name of its part.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// What drew the frames and how large they were.
    pub(crate) conditions: String,
    intervals: Vec<(&'static str, f64)>,
}

impl Report {
    pub(crate) fn add(&mut self, part: &'static str, interval: f64) {
        self.intervals.push((part, interval));
    }

    /// The names of the parts in the order of the script.
    fn parts(&self) -> Vec<&'static str> {
        let mut parts = Vec::new();
        for (part, _) in &self.intervals {
            if !parts.contains(part) {
                parts.push(*part);
            }
        }
        parts
    }
}

impl fmt::Display for Report {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "{}", self.conditions)?;
        writeln!(
            formatter,
            "{:<24} {:>7} {:>8} {:>8} {:>8} {:>8} {:>9}",
            "Interval in ms", "frames", "median", "95 %", "99 %", "longest", "in budget"
        )?;
        for part in self.parts() {
            let intervals = self.intervals.iter().filter(|(of, _)| *of == part);
            row(formatter, part, intervals.map(|(_, interval)| *interval))?;
        }
        let all = self.intervals.iter().map(|(_, interval)| *interval);
        row(formatter, "whole script", all)
    }
}

fn row(
    formatter: &mut fmt::Formatter<'_>,
    name: &str,
    intervals: impl Iterator<Item = f64>,
) -> fmt::Result {
    let mut intervals: Vec<_> = intervals.collect();
    intervals.sort_by(f64::total_cmp);
    let at = |percent: usize| {
        let place = (intervals.len() * percent).div_ceil(100).saturating_sub(1);
        intervals.get(place).copied().unwrap_or(f64::NAN)
    };
    let within = intervals.partition_point(|interval| *interval <= BUDGET);
    let share = within * 1_000 / intervals.len().max(1);
    writeln!(
        formatter,
        "{name:<24} {:>7} {:>8.2} {:>8.2} {:>8.2} {:>8.2} {:>6}.{} %",
        intervals.len(),
        at(50),
        at(95),
        at(99),
        at(100),
        share / 10,
        share % 10,
    )
}
