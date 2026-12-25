// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Imports `WinTrack` plans and prints what was recognised.
//!
//! `spwk-spike-wintrack-import <file or folder>… [--svg <folder>]`

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

use spwk_spike_wintrack_import::{
    ArticleNumber, ArticleShapes, Content, Issue, Layout, ParseError, Plan, render_svg,
};
use thiserror::Error;

/// Extension of plan files, compared without case.
const PLAN_EXTENSION: &str = "tra";
const USAGE: &str = "usage: spwk-spike-wintrack-import <file or folder>... [--svg <folder>]";

#[derive(Debug, Error)]
enum CliError {
    #[error("{USAGE}")]
    Usage,
    #[error("{}: {source}", path.display())]
    File { path: PathBuf, source: io::Error },
    #[error("cannot write the output: {0}")]
    Output(#[from] io::Error),
}

#[derive(Debug, Default)]
struct Options {
    inputs: Vec<PathBuf>,
    svg_folder: Option<PathBuf>,
}

/// Counts of one imported plan.
#[derive(Debug, Default)]
struct Summary {
    track: usize,
    track_with_number: usize,
    drawings: usize,
    library_objects: usize,
    unknown_drawings: usize,
    unresolved_endpoints: usize,
    ambiguous_joints: usize,
    joint_gaps: usize,
    largest_gap: f64,
    height_steps: usize,
}

fn main() -> ExitCode {
    match run(env::args_os().skip(1)) {
        Ok(code) => code,
        Err(error) => {
            // Without a working error output, the exit code still reports the failure.
            match writeln!(io::stderr(), "{error}") {
                Ok(()) | Err(_) => ExitCode::FAILURE,
            }
        }
    }
}

fn run(arguments: impl Iterator<Item = OsString>) -> Result<ExitCode, CliError> {
    let options = parse_options(arguments)?;
    let mut plans = Vec::new();
    let mut failures = Vec::new();
    for path in find_plans(&options.inputs)? {
        let bytes = fs::read(&path).map_err(|source| CliError::File {
            path: path.clone(),
            source,
        });
        match Plan::parse(&bytes?) {
            Ok(plan) => plans.push((path, plan)),
            Err(error) => failures.push((path, error)),
        }
    }
    let shapes = ArticleShapes::learn(plans.iter().map(|(_, plan)| plan));
    let mut output = io::stdout().lock();
    for (path, plan) in &plans {
        let layout = Layout::from_plan(plan, &shapes);
        print_summary(&mut output, path, plan, &layout)?;
        if let Some(folder) = &options.svg_folder {
            write_svg(folder, path, &layout)?;
        }
    }
    print_failures(&mut output, &failures)?;
    writeln!(
        output,
        "{} imported, {} failed",
        plans.len(),
        failures.len()
    )?;
    let succeeded = failures.is_empty() && !plans.is_empty();
    Ok(if succeeded {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn parse_options(arguments: impl Iterator<Item = OsString>) -> Result<Options, CliError> {
    let mut options = Options::default();
    let mut arguments = arguments;
    while let Some(argument) = arguments.next() {
        if argument == "--svg" {
            options.svg_folder = Some(arguments.next().ok_or(CliError::Usage)?.into());
        } else {
            options.inputs.push(argument.into());
        }
    }
    if options.inputs.is_empty() {
        Err(CliError::Usage)
    } else {
        Ok(options)
    }
}

fn find_plans(inputs: &[PathBuf]) -> Result<Vec<PathBuf>, CliError> {
    let mut plans = Vec::new();
    for input in inputs {
        if !input.is_dir() {
            plans.push(input.clone());
            continue;
        }
        let failed = |source| CliError::File {
            path: input.clone(),
            source,
        };
        for entry in fs::read_dir(input).map_err(failed)? {
            let path = entry.map_err(failed)?.path();
            if path
                .extension()
                .is_some_and(|found| found.eq_ignore_ascii_case(PLAN_EXTENSION))
            {
                plans.push(path);
            }
        }
    }
    plans.sort();
    Ok(plans)
}

fn write_svg(folder: &Path, plan: &Path, layout: &Layout) -> Result<(), CliError> {
    let name = plan.file_stem().unwrap_or(plan.as_os_str());
    let path = folder.join(name).with_extension("svg");
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(&path, render_svg(layout)))
        .map_err(|source| CliError::File { path, source })
}

fn summarize(layout: &Layout) -> Summary {
    let mut summary = Summary::default();
    for item in &layout.items {
        match &item.content {
            Content::Track(_) => {
                summary.track += 1;
                if item.article.number != ArticleNumber::Unknown {
                    summary.track_with_number += 1;
                }
            }
            Content::Drawing(_) => summary.drawings += 1,
            Content::LibraryObject => summary.library_objects += 1,
            Content::UnknownDrawing(_) => summary.unknown_drawings += 1,
            _ => {}
        }
    }
    for issue in &layout.issues {
        match issue {
            Issue::UnresolvedEndpoint(_) => summary.unresolved_endpoints += 1,
            Issue::AmbiguousJoint(_) => summary.ambiguous_joints += 1,
            Issue::JointGap { distance, .. } => {
                summary.joint_gaps += 1;
                summary.largest_gap = summary.largest_gap.max(*distance);
            }
            Issue::HeightStep { .. } => summary.height_steps += 1,
            // Counted with the items above.
            Issue::UnknownLibraryObject(_) | Issue::UnknownDrawing(_) | _ => {}
        }
    }
    summary
}

fn print_summary(
    output: &mut impl Write,
    path: &Path,
    plan: &Plan,
    layout: &Layout,
) -> io::Result<()> {
    let summary = summarize(layout);
    let version = plan
        .format_version()
        .unwrap_or_else(|| "unknown".to_owned());
    writeln!(output, "{} (format {version})", path.display())?;
    writeln!(
        output,
        "  {} objects: {} track pieces ({} with article number), {} drawings, {} library objects",
        layout.items.len(),
        summary.track,
        summary.track_with_number,
        summary.drawings,
        summary.library_objects,
    )?;
    writeln!(
        output,
        "  open: {} unknown drawings, {} unresolved endpoints, {} ambiguous joints, \
         {} joint gaps (largest {:.1} mm), {} height steps",
        summary.unknown_drawings,
        summary.unresolved_endpoints,
        summary.ambiguous_joints,
        summary.joint_gaps,
        summary.largest_gap,
        summary.height_steps,
    )
}

fn print_failures(output: &mut impl Write, failures: &[(PathBuf, ParseError)]) -> io::Result<()> {
    for (path, error) in failures {
        writeln!(output, "{}: {error}", path.display())?;
    }
    Ok(())
}
