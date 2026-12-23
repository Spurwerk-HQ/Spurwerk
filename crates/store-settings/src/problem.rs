// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What can be wrong with the settings file.

use spwk_ports_platform::api::FileError;

/// Why settings from the file are not used; the text repeats nothing of the file's content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SettingsProblem {
    /// The file cannot be read.
    #[error("the settings file cannot be read: {0}")]
    Unreadable(#[from] FileError),
    /// The file is no TOML or does not name its schema version.
    #[error("the settings file is damaged at line {line}")]
    Damaged {
        /// Line number, starting at 1.
        line: usize,
    },
    /// A newer version of the program wrote the file.
    #[error("a newer version wrote the settings file")]
    Newer,
    /// The file of an older version cannot be converted.
    #[error("the settings of schema version {from} cannot be converted")]
    Migration {
        /// The schema version of the file.
        from: usize,
    },
    /// One setting has a value of the wrong kind; the others are used.
    #[error("the setting `{name}` has a value of the wrong kind")]
    WrongValue {
        /// Name of the setting.
        name: &'static str,
    },
}

/// Why the settings were not saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SaveError {
    /// The file holds something this program cannot read and must not lose.
    #[error("the settings file is kept because this version cannot read it")]
    Protected,
    /// The file cannot be written.
    #[error("the settings file cannot be written: {0}")]
    File(#[from] FileError),
}
