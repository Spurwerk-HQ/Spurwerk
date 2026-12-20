// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared change log of the probe: every line goes to the window, standard output and a file.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

struct Inner {
    started: Instant,
    file: Option<File>,
    lines: Vec<String>,
}

/// Timestamped lines since the start of the probe, shared between threads.
#[derive(Clone)]
pub struct Log(Arc<Mutex<Inner>>);

impl Log {
    /// Opens the log file, truncating it.
    pub fn new(path: &Path) -> Self {
        Self(Arc::new(Mutex::new(Inner {
            started: Instant::now(),
            file: File::create(path).ok(),
            lines: Vec::new(),
        })))
    }

    /// Appends one line, prefixed with the seconds since start.
    pub fn line(&self, text: impl AsRef<str>) {
        let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let line = format!("{:9.3}s  {}", inner.started.elapsed().as_secs_f64(), text.as_ref());
        println!("{line}");
        if let Some(f) = inner.file.as_mut() {
            let _ = writeln!(f, "{line}");
            let _ = f.flush();
        }
        inner.lines.push(line);
    }

    /// The last `n` lines logged.
    pub fn tail(&self, n: usize) -> Vec<String> {
        let inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        inner.lines[inner.lines.len().saturating_sub(n)..].to_vec()
    }
}
