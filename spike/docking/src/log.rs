// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The event log: every undock, dock, save, restore and stop, with the window geometry, appended
//! to a file and printed.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::Path;
use std::time::Instant;

/// Appends timestamped lines to the log file.
pub struct EventLog {
    file: Option<File>,
    start: Instant,
}

impl EventLog {
    /// Opens the log for appending; without a file the lines are only printed.
    pub fn open(path: &Path) -> Self {
        let file = OpenOptions::new().create(true).append(true).open(path);
        if let Err(e) = &file {
            eprintln!("event log {}: {e}", path.display());
        }
        Self {
            file: file.ok(),
            start: Instant::now(),
        }
    }

    /// Writes one event and returns the line, for the Messages panel.
    pub fn event(&mut self, text: &str) -> String {
        let line = format!("[{:8.3} s] {text}", self.start.elapsed().as_secs_f64());
        println!("{line}");
        if let Some(file) = &mut self.file
            && let Err(e) = writeln!(file, "{line}")
        {
            eprintln!("event log: {e}");
            self.file = None;
        }
        line
    }
}
