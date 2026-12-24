// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Prints the preview of an import and, on request, draws the plan as SVG.
//!
//! `cargo run --example inspect -- <layout or parameter file> [--scales <xtrkcad.xtq>]
//! [--params <folder>] [--svg <file>]`

#![allow(clippy::print_stdout, reason = "the program's output is its purpose")]

mod svg;

use std::env;
use std::error::Error;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use proptest as _;
use spwk_spike_import_xtrackcad::{
    ArticleMatch, CatalogueImport, Finding, ImportPlan, ImportSummary, Limits, Omissions,
    ScaleTable, TrackEntry, import_layout, import_library, match_articles,
};
use thiserror as _;
use zip as _;

const FINDINGS_SHOWN: usize = 20;
const PARAMETER_SUFFIX: &str = "xtp";
const USAGE: &str = "usage: inspect <layout or parameter file> [--scales <xtrkcad.xtq>] \
                     [--params <folder>] [--svg <file>]";

#[derive(Default)]
struct Arguments {
    file: Option<PathBuf>,
    scales: Option<PathBuf>,
    params: Option<PathBuf>,
    svg: Option<PathBuf>,
}

impl Arguments {
    fn read() -> Self {
        let mut found = Self::default();
        let mut arguments = env::args_os().skip(1);
        while let Some(argument) = arguments.next() {
            match argument.to_str() {
                Some("--scales") => found.scales = arguments.next().map(PathBuf::from),
                Some("--params") => found.params = arguments.next().map(PathBuf::from),
                Some("--svg") => found.svg = arguments.next().map(PathBuf::from),
                _ => found.file = Some(PathBuf::from(argument)),
            }
        }
        found
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments = Arguments::read();
    let file = arguments.file.ok_or(USAGE)?;
    let scales = match arguments.scales {
        Some(path) => ScaleTable::parse(&fs::read_to_string(path)?),
        None => ScaleTable::default(),
    };
    if is_parameter_file(&file) {
        print_library(&import_library(&fs::read(file)?, &scales, &Limits::default())?);
        return Ok(());
    }
    let plan = import_layout(&fs::read(file)?, &scales, &Limits::default())?;
    print_plan(&plan);
    if let Some(folder) = arguments.params {
        print_matches(&plan, &track_entries(&folder, &scales)?);
    }
    if let Some(path) = arguments.svg {
        fs::write(path, svg::draw(&plan))?;
    }
    Ok(())
}

fn is_parameter_file(path: &Path) -> bool {
    path.extension() == Some(OsStr::new(PARAMETER_SUFFIX))
}

/// The track articles of all parameter files in a folder.
fn track_entries(folder: &Path, scales: &ScaleTable) -> Result<Vec<TrackEntry>, Box<dyn Error>> {
    let mut entries = Vec::new();
    for file in fs::read_dir(folder)? {
        let path = file?.path();
        if is_parameter_file(&path) {
            entries.extend(import_library(&fs::read(path)?, scales, &Limits::default())?.tracks);
        }
    }
    Ok(entries)
}

fn print_plan(plan: &ImportPlan) {
    let summary = ImportSummary::new(plan);
    println!("Title:       {}", plan.title.replace('\n', " / "));
    match plan.scale {
        Some(scale) => println!(
            "Scale:       {} (1:{}, gauge {:.2} mm)",
            plan.scale_name, scale.ratio, scale.gauge_mm
        ),
        None => println!("Scale:       {} (unknown)", plan.scale_name),
    }
    if let Some(room) = plan.room {
        println!("Room:        {:.0} mm x {:.0} mm", room.x_mm, room.y_mm);
    }
    println!("Layers:      {}", plan.layers.len());
    println!("Track:       {:?}, {} hidden", summary.tracks, summary.hidden_tracks);
    println!("Connections: {}, {} open ends", plan.joints.len(), summary.open_ends);
    println!("Heights:     {} ends", summary.heights);
    println!("Drawings:    {:?}, {} labels", summary.drawings, plan.labels.len());
    println!("Vehicles:    {} (for the Collection)", plan.vehicles.len());
    println!("Articles:");
    for (article, count) in &summary.track_articles {
        println!("  {count:4} x {} {} ({})", article.brand, article.number, article.name);
    }
    print_findings(&plan.findings);
    print_omissions(&plan.omitted);
}

fn print_library(library: &CatalogueImport) {
    println!("Contents:    {}", library.name);
    println!("Track:       {}", library.tracks.len());
    println!("Structures:  {}", library.structures.len());
    println!("Vehicles:    {}", library.vehicles.len());
    print_findings(&library.findings);
    print_omissions(&library.omitted);
}

fn print_findings(findings: &[Finding]) {
    println!("Findings:    {}", findings.len());
    for finding in findings.iter().take(FINDINGS_SHOWN) {
        println!("  {finding}");
    }
}

fn print_omissions(omitted: &Omissions) {
    println!("Left out on purpose:");
    for (omission, count) in omitted.iter() {
        println!("  {count:4} x {omission}");
    }
}

fn print_matches(plan: &ImportPlan, entries: &[TrackEntry]) {
    let matches = match_articles(plan, entries);
    let count = |is_wanted: fn(&ArticleMatch) -> bool| {
        matches.iter().filter(|found| is_wanted(found)).count()
    };
    println!(
        "Matches:     {} found, {} of another shape, {} missing",
        count(|found| matches!(found, ArticleMatch::Found(_))),
        count(|found| matches!(found, ArticleMatch::OtherShape(_))),
        count(|found| matches!(found, ArticleMatch::Missing)),
    );
}
