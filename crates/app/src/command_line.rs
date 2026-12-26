// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The options both programs take.

use std::ffi::OsString;
use std::path::PathBuf;

const DATA_ROOT: &str = "--data-root";

/// The options given at the start.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct CommandLine {
    /// The folder to use instead of the installation's data root.
    pub(crate) data_root: Option<PathBuf>,
    /// The file of the Project to open.
    pub(crate) project: Option<PathBuf>,
}

/// Why the options cannot be followed.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum UsageError {
    /// The program has no such option.
    #[error("unknown option {0}")]
    Unknown(String),
    /// The option has no value after it.
    #[error("option {0} without a value")]
    MissingValue(&'static str),
    /// More files are given than the program can open.
    #[error("more files than the program opens")]
    TooManyFiles,
}

impl CommandLine {
    /// Reads the arguments after the program's name; the last value of an option counts.
    pub(crate) fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Self, UsageError> {
        let mut arguments = arguments.into_iter();
        let mut options = Self::default();
        while let Some(argument) = arguments.next() {
            if argument == DATA_ROOT {
                let folder = arguments.next();
                let folder = folder.ok_or(UsageError::MissingValue(DATA_ROOT))?;
                options.data_root = Some(folder.into());
            } else if argument.as_encoded_bytes().starts_with(b"-") {
                let argument = argument.to_string_lossy().into_owned();
                return Err(UsageError::Unknown(argument));
            } else if options.project.replace(argument.into()).is_some() {
                return Err(UsageError::TooManyFiles);
            }
        }
        Ok(options)
    }

    /// Refuses a file, for a program that opens none.
    pub(crate) fn without_project(self) -> Result<Self, UsageError> {
        if self.project.is_some() {
            Err(UsageError::TooManyFiles)
        } else {
            Ok(self)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Result<CommandLine, UsageError> {
        CommandLine::parse(arguments.iter().map(OsString::from))
    }

    #[test]
    fn takes_the_data_root() {
        assert_eq!(parse(&[]), Ok(CommandLine::default()));
        let options = parse(&["--data-root", "a folder"]).unwrap();
        assert_eq!(options.data_root, Some("a folder".into()));
    }

    #[test]
    fn takes_one_project() {
        let options = parse(&["My layout.spwk"]).unwrap();
        assert_eq!(options.project, Some("My layout.spwk".into()));
        assert_eq!(options.without_project(), Err(UsageError::TooManyFiles));
        assert_eq!(parse(&["a", "b"]), Err(UsageError::TooManyFiles));
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        let error = UsageError::Unknown("--dataroot".to_owned());
        assert_eq!(parse(&["--dataroot", "x"]), Err(error));
        let error = UsageError::MissingValue("--data-root");
        assert_eq!(parse(&["--data-root"]), Err(error));
    }
}
