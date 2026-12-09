// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Change log of the spike: every line goes to the window, standard output and a file.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

/// Timestamped lines since the start of the app.
pub struct Log {
    started: Instant,
    file: Option<File>,
    lines: Vec<String>,
}

impl Log {
    /// Opens the log file, truncating it.
    pub fn new(path: &Path) -> Self {
        Self {
            started: Instant::now(),
            file: File::create(path).ok(),
            lines: Vec::new(),
        }
    }

    /// Appends one line, prefixed with the seconds since start.
    pub fn line(&mut self, text: impl AsRef<str>) {
        let line = format!(
            "{:9.3}s  {}",
            self.started.elapsed().as_secs_f64(),
            text.as_ref()
        );
        println!("{line}");
        if let Some(f) = self.file.as_mut() {
            let _ = writeln!(f, "{line}");
            let _ = f.flush();
        }
        self.lines.push(line);
    }

    /// The lines logged so far.
    pub fn lines(&self) -> &[String] {
        &self.lines
    }
}
