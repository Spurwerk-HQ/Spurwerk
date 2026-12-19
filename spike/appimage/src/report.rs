// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The `key=value` lines the spike prints and writes into the data root.

use std::fmt::Display;
use std::path::Path;

/// Ordered `key=value` lines.
#[derive(Default)]
pub struct Report {
    lines: Vec<String>,
}

impl Report {
    /// Appends one line.
    pub fn add(&mut self, key: &str, value: impl Display) {
        self.lines.push(format!("{key}={value}"));
    }

    /// Appends a path, or `unset` when there is none.
    pub fn add_path(&mut self, key: &str, value: Option<&Path>) {
        match value {
            Some(path) => self.add(key, path.display()),
            None => self.add(key, "unset"),
        }
    }

    /// Returns all lines, each ended by a line feed.
    pub fn text(&self) -> String {
        self.lines.iter().map(|line| format!("{line}\n")).collect()
    }
}
