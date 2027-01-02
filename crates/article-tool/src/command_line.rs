// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the caller wants.

use std::ffi::OsString;
use std::path::PathBuf;

/// How to call the program.
pub(crate) const USAGE: &str = "\
Usage:
  spurwerk-articles derive <file>...   compute the geometry from the measures and write the files
  spurwerk-articles check <file>...    check data sets without changing them";

/// What to do with the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Task {
    /// Computes the geometry and writes the files in their fixed order.
    Derive,
    /// Says what is wrong with the files.
    Check,
}

/// A task with its files, or `None` if the arguments give none.
pub(crate) fn parse(mut arguments: impl Iterator<Item = OsString>) -> Option<(Task, Vec<PathBuf>)> {
    let task = match arguments.next()?.to_str()? {
        "derive" => Task::Derive,
        "check" => Task::Check,
        _ => return None,
    };
    let files: Vec<_> = arguments.map(PathBuf::from).collect();
    (!files.is_empty()).then_some((task, files))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(arguments: &[&str]) -> Option<(Task, Vec<PathBuf>)> {
        parse(arguments.iter().map(OsString::from))
    }

    #[test]
    fn a_task_needs_a_file() {
        let files = vec![PathBuf::from("a.json"), PathBuf::from("b.json")];
        assert_eq!(
            parsed(&["check", "a.json", "b.json"]),
            Some((Task::Check, files))
        );
        let files = vec![PathBuf::from("a.json")];
        assert_eq!(parsed(&["derive", "a.json"]), Some((Task::Derive, files)));
        for arguments in [&[][..], &["check"], &["a.json"]] {
            assert_eq!(parsed(arguments), None);
        }
    }
}
