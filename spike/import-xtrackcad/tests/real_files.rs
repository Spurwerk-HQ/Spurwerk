// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Imports every layout and parameter file below the folder that `SPWK_REAL_LAYOUTS` names.
//!
//! Without the variable the test is skipped and says so. It never runs in CI, and the files are
//! never committed. `--nocapture` shows the counts.

#![allow(clippy::print_stdout, reason = "the counts are for the person who runs the test")]

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use proptest as _;
use spwk_spike_import_xtrackcad::{
    End, Finding, FindingReason, ImportError, Limits, Omissions, ScaleTable, Segment, TrackPath,
    import_layout, import_library,
};
use thiserror as _;
use zip as _;

const FOLDER_VARIABLE: &str = "SPWK_REAL_LAYOUTS";
/// The distance within which the tool that wrote the files joins two ends: 0.1 inch.
const TOLERANCE_MM: f64 = 2.54;
const TURN_TOLERANCE_DEG: f64 = 6.0;

#[derive(Default)]
struct Tally {
    files: usize,
    tracks: usize,
    paths: usize,
    /// Paths whose direction differs from that of their end.
    turned: usize,
    joints: usize,
    structures: usize,
    vehicles: usize,
    findings: BTreeMap<String, usize>,
    omitted: Omissions,
}

impl Tally {
    fn add_paths(&mut self, place: &str, ends: &[End], paths: &[TrackPath]) {
        self.tracks += 1;
        for path in paths {
            self.paths += 1;
            let from = ends[path.from_end];
            let (first, last) = (path.segments[0], path.segments[path.segments.len() - 1]);
            assert!(first.start().distance_mm(from.position) <= TOLERANCE_MM, "{place}");
            let entry = turn_deg(heading(&first), from.direction_deg + 180.0);
            let exit = path.to_end.map_or(0.0, |to_end| {
                assert!(last.end().distance_mm(ends[to_end].position) <= TOLERANCE_MM, "{place}");
                turn_deg(heading(&last.reversed()), ends[to_end].direction_deg + 180.0)
            });
            if entry.max(exit) > TURN_TOLERANCE_DEG {
                self.turned += 1;
                println!("{place}: directions differ by {entry:.1}° and {exit:.1}°");
            }
        }
    }

    fn add_findings(&mut self, file: &Path, findings: &[Finding]) {
        for finding in findings {
            let kind = match &finding.reason {
                FindingReason::Damaged(_) | FindingReason::CutOff => {
                    println!("{}: {finding}", file.display());
                    "damaged"
                }
                FindingReason::NotImported(keyword) => keyword,
                FindingReason::UnknownScale(_) => "unknown scale",
                FindingReason::LooseEnd { .. } => "loose end",
                FindingReason::Gap { .. } => "gap",
                FindingReason::BrokenPath(_) => "broken path",
                FindingReason::NoPath => "no path",
                FindingReason::DocumentToAttach(_) => "document to attach",
                _ => "other",
            };
            *self.findings.entry(kind.to_owned()).or_default() += 1;
        }
    }

    fn print(&self, kind: &str) {
        println!(
            "{} {kind}: {} tracks, {} paths ({} turned), {} joints, {} structures, {} vehicles, \
             findings {:?}, omitted {:?}",
            self.files,
            self.tracks,
            self.paths,
            self.turned,
            self.joints,
            self.structures,
            self.vehicles,
            self.findings,
            self.omitted
        );
    }
}

fn files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// The direction of travel at the start of a segment, in degrees.
fn heading(segment: &Segment) -> f64 {
    let (from, to) = match *segment {
        Segment::Line { start, end } => (start, end),
        Segment::Bezier { start, start_control, .. } => (start, start_control),
        Segment::Arc { start_deg, sweep_deg, .. } => {
            return start_deg + 90.0_f64.copysign(sweep_deg);
        }
    };
    (to.y_mm - from.y_mm).atan2(to.x_mm - from.x_mm).to_degrees()
}

fn turn_deg(from_deg: f64, to_deg: f64) -> f64 {
    ((to_deg - from_deg + 180.0).rem_euclid(360.0) - 180.0).abs()
}

fn add_layout(tally: &mut Tally, file: &Path) -> Result<(), ImportError> {
    let plan = import_layout(&fs::read(file).unwrap(), &ScaleTable::default(), &Limits::default())?;
    tally.files += 1;
    for track in &plan.tracks {
        let place = format!("{}:{}", file.display(), track.line);
        tally.add_paths(&place, &track.ends, &track.paths);
    }
    tally.joints += plan.joints.len();
    tally.structures += plan.drawings.iter().filter(|drawing| drawing.article.is_some()).count();
    tally.vehicles += plan.vehicles.len();
    tally.omitted.merge(&plan.omitted);
    tally.add_findings(file, &plan.findings);
    Ok(())
}

fn add_library(tally: &mut Tally, file: &Path) -> Result<(), ImportError> {
    let library =
        import_library(&fs::read(file).unwrap(), &ScaleTable::default(), &Limits::default())?;
    tally.files += 1;
    for entry in &library.tracks {
        let place = format!("{}:{}", file.display(), entry.label.line);
        tally.add_paths(&place, &entry.ends, &entry.paths);
    }
    tally.structures += library.structures.len();
    tally.vehicles += library.vehicles.len();
    tally.omitted.merge(&library.omitted);
    tally.add_findings(file, &library.findings);
    Ok(())
}

#[test]
fn real_files_are_read_and_their_track_stays_connected() {
    let Some(folder) = env::var_os(FOLDER_VARIABLE) else {
        // The test harness does not capture this stream, so the line shows without an option.
        writeln!(io::stderr(), "skipped: {FOLDER_VARIABLE} is not set").unwrap();
        return;
    };
    let mut found = Vec::new();
    files(Path::new(&folder), &mut found);
    let (mut layouts, mut libraries) = (Tally::default(), Tally::default());
    for file in &found {
        let result = match file.extension().and_then(OsStr::to_str) {
            Some("xtc" | "xtce") => add_layout(&mut layouts, file),
            Some("xtp") => add_library(&mut libraries, file),
            _ => Ok(()),
        };
        result.unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    }
    layouts.print("layouts");
    libraries.print("parameter files");
    assert!(layouts.files + libraries.files > 0, "no file to import in the folder");
    assert_eq!(layouts.findings.get("damaged"), None);
    assert_eq!(layouts.findings.get("loose end"), None);
}
