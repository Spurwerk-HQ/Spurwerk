// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Has veraPDF check a PDF of every kind of document (ADR-0034).

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

use super::Completion;
use super::StepError;
use super::cargo;
use crate::repository::Repository;

/// veraPDF 1.30.4.
const VALIDATOR: &str =
    "verapdf/cli@sha256:13572fba3d483b63957fa7400a8f20fe6d26352fababc06a0bc36154fc822290";
/// PDF/A-4, PDF/UA-2 and WTPDF 1.0 for accessibility and for reuse.
const PROFILES: [&str; 4] = ["4", "ua2", "wt1a", "wt1r"];

/// Where the files are written; Git ignores it.
const SAMPLE_FOLDER: &str = "out/pdf";
/// The variable that tells the tests of `export-print` the folder.
const SAMPLE_VARIABLE: &str = "SPWK_PDF_SAMPLES";

/// Writes the files and checks each against every profile, or skips that where Linux containers
/// cannot run. The Linux runners of CI can, so there it fails instead.
pub(super) fn check(repository: &Repository) -> Result<Completion, StepError> {
    if !can_run_containers() {
        if cfg!(target_os = "linux") && env::var_os("CI").is_some() {
            return Err(StepError::NoContainers);
        }
        return Ok(Completion::Skipped(
            "Docker does not run Linux containers here",
        ));
    }
    let folder = repository.root().join(SAMPLE_FOLDER);
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    let tests = "test --package spwk-export-print --test conformance --locked";
    cargo(
        repository,
        tests,
        Some((SAMPLE_VARIABLE, folder.as_os_str())),
    )?;
    let failed: Vec<&str> = PROFILES
        .into_iter()
        .filter_map(|profile| match conforms(&folder, profile) {
            Ok(true) => None,
            Ok(false) => Some(Ok(profile)),
            Err(error) => Some(Err(error)),
        })
        .collect::<Result<_, _>>()?;
    if failed.is_empty() {
        return Ok(Completion::Done);
    }
    Err(StepError::Conformance(failed.join(", ")))
}

fn can_run_containers() -> bool {
    let server = Command::new("docker")
        .args(["version", "--format", "{{.Server.Os}}"])
        .output();
    server.is_ok_and(|output| output.status.success() && output.stdout.trim_ascii() == b"linux")
}

/// Whether every file in `folder` meets `profile`; veraPDF names those that do not.
fn conforms(folder: &Path, profile: &str) -> Result<bool, StepError> {
    let mut volume = OsString::from(folder);
    volume.push(":/data:ro");
    let status = Command::new("docker")
        .args(["run", "--rm", "--network", "none", "--volume"])
        .arg(volume)
        .args([VALIDATOR, "--flavour", profile, "--format", "text", "/data"])
        .status()
        .map_err(StepError::StartDocker)?;
    Ok(status.success())
}
