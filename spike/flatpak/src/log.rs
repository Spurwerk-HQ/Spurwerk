// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Log of the spike: every line goes to standard output and is appended to `spike-log.txt`.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Appends timestamped lines to the log file of the data root.
#[derive(Clone)]
pub struct Log {
    file: PathBuf,
}

impl Log {
    /// Uses `spike-log.txt` in `root`, creating the folder if needed.
    pub fn open(root: &Path) -> Self {
        let _ = std::fs::create_dir_all(root);
        Self {
            file: root.join("spike-log.txt"),
        }
    }

    /// Appends one line, prefixed with the Unix time in seconds and milliseconds.
    pub fn line(&self, text: impl AsRef<str>) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let line = format!(
            "{}.{:03}  {}",
            now.as_secs(),
            now.subsec_millis(),
            text.as_ref()
        );
        println!("{line}");
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.file) {
            let _ = writeln!(f, "{line}");
        }
    }
}
