// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The paths the spike keeps between runs: recent Projects, the backup folder, import folders.
//!
//! Stored in `state.tsv` in the data root, one `kind<TAB>path` per line, as a stand-in for the
//! recent-Projects list and the backup and import settings of the app.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::failure::Failure;
use crate::log::Log;

/// What a recorded path is used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A Project file, opened or saved.
    Project,
    /// The folder automatic backups go to.
    Backup,
    /// A folder of another tool's installation to import from.
    Import,
}

impl Kind {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "project" => Some(Self::Project),
            "backup" => Some(Self::Backup),
            "import" => Some(Self::Import),
            _ => None,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Project => "project",
            Self::Backup => "backup",
            Self::Import => "import",
        })
    }
}

/// The recorded paths and the file they are kept in.
pub struct State {
    file: PathBuf,
    entries: Vec<(Kind, PathBuf)>,
}

impl State {
    /// Reads `state.tsv` from `root`; a missing or unreadable file gives an empty state.
    pub fn load(root: &Path) -> Self {
        let file = root.join("state.tsv");
        let entries = std::fs::read_to_string(&file)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| {
                let (kind, path) = line.split_once('\t')?;
                Some((Kind::parse(kind)?, PathBuf::from(path)))
            })
            .collect();
        Self { file, entries }
    }

    /// Records `path` under `kind` unless it is recorded already.
    pub fn add(&mut self, log: &Log, kind: Kind, path: PathBuf) {
        if !self.entries.iter().any(|(k, p)| *k == kind && *p == path) {
            log.line(format!("record {kind}: {}", path.display()));
            self.entries.push((kind, path));
        }
    }

    /// The recorded paths of one kind, oldest first.
    pub fn paths(&self, kind: Kind) -> Vec<PathBuf> {
        self.entries
            .iter()
            .filter(|(k, _)| *k == kind)
            .map(|(_, p)| p.clone())
            .collect()
    }

    /// Every recorded path with its kind.
    pub fn all(&self) -> Vec<(Kind, PathBuf)> {
        self.entries.clone()
    }

    /// Writes `state.tsv`.
    ///
    /// # Errors
    ///
    /// [`Failure::Io`] if the file cannot be written.
    pub fn save(&self, log: &Log) -> Result<(), Failure> {
        let text: String = self
            .entries
            .iter()
            .map(|(kind, path)| format!("{kind}\t{}\n", path.display()))
            .collect();
        std::fs::write(&self.file, text).map_err(|e| Failure::Io("write state.tsv", e))?;
        log.line(format!("state: {} entries", self.entries.len()));
        Ok(())
    }
}
