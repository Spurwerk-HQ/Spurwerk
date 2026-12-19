// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Facts about the machine and the environment the spike was started with.

use std::fs;
use std::path::PathBuf;

use crate::report::Report;

/// Environment variables the AppImage runtime sets or the data root depends on.
const VARIABLES: [&str; 10] = [
    "HOME",
    "XDG_DATA_HOME",
    "XDG_CONFIG_HOME",
    "SPWK_DATA_ROOT",
    "APPIMAGE",
    "APPDIR",
    "ARGV0",
    "OWD",
    "TMPDIR",
    "PATH",
];

/// Adds the operating system, kernel, architecture, user, working folder and environment.
pub fn add_to(report: &mut Report) {
    report.add("os", os_name().as_deref().unwrap_or("unknown"));
    report.add(
        "kernel",
        first_line("/proc/sys/kernel/osrelease")
            .as_deref()
            .unwrap_or("unknown"),
    );
    report.add("arch", std::env::consts::ARCH);
    report.add("uid", real_uid().as_deref().unwrap_or("unknown"));
    report.add_path("cwd", std::env::current_dir().ok().as_deref());
    for name in VARIABLES {
        match std::env::var_os(name) {
            Some(value) => report.add(&format!("env.{name}"), value.to_string_lossy()),
            None => report.add(&format!("env.{name}"), "unset"),
        }
    }
}

/// The value of an environment variable as a path, or `None` when it is unset or empty.
pub fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// `PRETTY_NAME` from `/etc/os-release`, without quotes.
fn os_name() -> Option<String> {
    let text = fs::read_to_string("/etc/os-release").ok()?;
    let value = text
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))?;
    Some(value.trim_matches('"').to_owned())
}

/// The first line of a text file.
fn first_line(path: &str) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    Some(text.lines().next()?.to_owned())
}

/// The real user ID, the first field of `Uid:` in `/proc/self/status`.
fn real_uid() -> Option<String> {
    let text = fs::read_to_string("/proc/self/status").ok()?;
    let fields = text.lines().find_map(|line| line.strip_prefix("Uid:"))?;
    Some(fields.split_whitespace().next()?.to_owned())
}
