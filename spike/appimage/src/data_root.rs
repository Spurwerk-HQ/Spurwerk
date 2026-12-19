// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The data root of ADR-0015 rules 1 and 4: the option, then `SPWK_DATA_ROOT`, then the portable
//! marker, then the default below `$XDG_DATA_HOME`.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::system::env_path;

/// Empty file in the program folder that selects the portable data folder.
const MARKER: &str = "spurwerk.portable";

/// The portable data folder, beside the marker.
const DATA_FOLDER: &str = "spurwerk-data";

/// Environment variable that selects another data root.
const VARIABLE: &str = "SPWK_DATA_ROOT";

/// File in the data root that counts the starts which found it.
const COUNTER: &str = "starts.txt";

/// Where the data root came from.
#[derive(Clone, Copy)]
pub enum Source {
    /// `--data-root <path>`.
    Option,
    /// `SPWK_DATA_ROOT`.
    Variable,
    /// `spurwerk.portable` in the program folder.
    Marker,
    /// `$XDG_DATA_HOME/spurwerk`, or `~/.local/share/spurwerk`.
    Default,
}

impl fmt::Display for Source {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Source::Option => "option",
            Source::Variable => "variable",
            Source::Marker => "marker",
            Source::Default => "default",
        })
    }
}

/// A resolved data root and its source.
pub struct Resolved {
    pub path: PathBuf,
    pub source: Source,
}

/// Why no data root could be resolved.
#[derive(Debug)]
pub enum Error {
    /// Neither `XDG_DATA_HOME` nor `HOME` is set, and nothing else selects a data root.
    NoHome,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoHome => formatter.write_str("neither XDG_DATA_HOME nor HOME is set"),
        }
    }
}

/// Resolves the data root in the order of ADR-0015 rule 1.
///
/// # Errors
///
/// [`Error::NoHome`] when only the default is left and it cannot be formed.
pub fn resolve(option: Option<PathBuf>, program_folder: Option<&Path>) -> Result<Resolved, Error> {
    if let Some(path) = option {
        return Ok(Resolved {
            path,
            source: Source::Option,
        });
    }
    if let Some(path) = env_path(VARIABLE) {
        return Ok(Resolved {
            path,
            source: Source::Variable,
        });
    }
    if let Some(folder) = program_folder
        && folder.join(MARKER).is_file()
    {
        return Ok(Resolved {
            path: folder.join(DATA_FOLDER),
            source: Source::Marker,
        });
    }
    default_root()
        .map(|path| Resolved {
            path,
            source: Source::Default,
        })
        .ok_or(Error::NoHome)
}

/// `$XDG_DATA_HOME/spurwerk` when it is absolute, otherwise `$HOME/.local/share/spurwerk`.
fn default_root() -> Option<PathBuf> {
    let base = env_path("XDG_DATA_HOME")
        .filter(|path| path.is_absolute())
        .or_else(|| env_path("HOME").map(|home| home.join(".local/share")))?;
    Some(base.join("spurwerk"))
}

/// Creates the data root if needed and counts this start in it.
///
/// # Errors
///
/// Any error from creating the folder or reading and writing the counter; a counter that is not
/// a number starts again at one.
pub fn record_start(root: &Path) -> io::Result<u64> {
    fs::create_dir_all(root)?;
    let counter = root.join(COUNTER);
    let previous = match fs::read_to_string(&counter) {
        Ok(text) => text.trim().parse::<u64>().unwrap_or(0),
        Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
        Err(error) => return Err(error),
    };
    let starts = previous.saturating_add(1);
    fs::write(&counter, format!("{starts}\n"))?;
    Ok(starts)
}
