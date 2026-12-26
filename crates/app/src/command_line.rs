// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The options both programs take.

use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) const DATA_ROOT: &str = "--data-root";
pub(crate) const REMOVE_DATA: &str = "--remove-data";
const REMOVE_DATA_UNATTENDED: &str = "--remove-data-unattended";
const DEFAULT_THEME: &str = "--default-theme";

/// What the program does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Task {
    /// What it is there for.
    #[default]
    Run,
    /// Asks which data of the program is deleted.
    RemoveData,
    /// Deletes the data of this version without a question.
    RemoveDataUnattended,
}

/// Which themes the program starts with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum StartThemes {
    /// Those that the user chose.
    #[default]
    Chosen,
    /// Those of a program without settings, for a theme that nobody can work with (ADR-0010).
    Default,
}

/// The options given at the start.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct CommandLine {
    /// The folder to use instead of the installation's data root.
    pub(crate) data_root: Option<PathBuf>,
    /// The file of the Project to open.
    pub(crate) project: Option<PathBuf>,
    pub(crate) task: Task,
    pub(crate) themes: StartThemes,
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
            } else if argument == REMOVE_DATA {
                options.task = Task::RemoveData;
            } else if argument == REMOVE_DATA_UNATTENDED {
                options.task = Task::RemoveDataUnattended;
            } else if argument == DEFAULT_THEME {
                options.themes = StartThemes::Default;
            } else if argument.as_encoded_bytes().starts_with(b"-") {
                let argument = argument.to_string_lossy().into_owned();
                return Err(UsageError::Unknown(argument));
            } else if options.project.replace(argument.into()).is_some() {
                return Err(UsageError::TooManyFiles);
            }
        }
        Ok(options)
    }

    /// Refuses what needs a window.
    pub(crate) fn without_window(self) -> Result<Self, UsageError> {
        if self.project.is_some() {
            Err(UsageError::TooManyFiles)
        } else if self.task == Task::RemoveData {
            Err(UsageError::Unknown(REMOVE_DATA.to_owned()))
        } else if self.themes == StartThemes::Default {
            Err(UsageError::Unknown(DEFAULT_THEME.to_owned()))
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
        assert_eq!(options.without_window(), Err(UsageError::TooManyFiles));
        assert_eq!(parse(&["a", "b"]), Err(UsageError::TooManyFiles));
    }

    #[test]
    fn a_window_can_open_with_the_default_theme() {
        let options = parse(&["--default-theme"]).unwrap();
        assert_eq!(options.themes, StartThemes::Default);
        let error = UsageError::Unknown(DEFAULT_THEME.to_owned());
        assert_eq!(options.without_window(), Err(error));
    }

    #[test]
    fn data_is_removed_with_questions_only_where_there_is_a_window() {
        let options = parse(&["--remove-data", "--data-root", "x"]).unwrap();
        assert_eq!(options.task, Task::RemoveData);
        let error = UsageError::Unknown(REMOVE_DATA.to_owned());
        assert_eq!(options.without_window(), Err(error));
        let options = parse(&["--remove-data-unattended"]).unwrap();
        assert_eq!(options.task, Task::RemoveDataUnattended);
        assert!(options.without_window().is_ok());
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        let error = UsageError::Unknown("--dataroot".to_owned());
        assert_eq!(parse(&["--dataroot", "x"]), Err(error));
        let error = UsageError::MissingValue("--data-root");
        assert_eq!(parse(&["--data-root"]), Err(error));
    }
}
