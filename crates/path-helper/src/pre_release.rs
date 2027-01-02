// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Adds the folder of a pre-release to the user's `PATH` and removes it again (ADR-0043 rule 1).

#![cfg_attr(windows, windows_subsystem = "windows")]

/// Names the journal in the registry; it never changes once a release carries it.
#[cfg(windows)]
const INSTALLER_ID: &str = "SpurwerkPrerelease";

#[cfg(windows)]
fn main() -> Result<(), msi_path_guard::InvalidInstallerId> {
    let installer = msi_path_guard::InstallerId::try_new(INSTALLER_ID)?;
    std::process::exit(msi_path_guard::run(&installer));
}

#[cfg(not(windows))]
fn main() {}
