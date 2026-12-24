// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One file with a data set.

use std::fs;
use std::io;
use std::path::Path;

use spwk_catalogue::api::SetFault;
use spwk_store_catalogue::api::DataSetError;
use spwk_store_catalogue::api::derive_geometry;
use spwk_store_catalogue::api::is_as_written;
use spwk_store_catalogue::api::read_published;

use crate::command_line::Task;

/// A reason why a file is refused.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Problem {
    #[error("cannot be read or written: {0}")]
    File(#[from] io::Error),
    #[error(transparent)]
    Content(#[from] DataSetError),
    #[error(transparent)]
    Fault(#[from] SetFault),
    #[error("is not written in the fixed order and form; \"derive\" writes it so")]
    Form,
}

/// Does `task` with `file` and returns everything that is wrong with it.
pub(crate) fn work(task: Task, file: &Path) -> Vec<Problem> {
    let done = match task {
        Task::Derive => derive(file),
        Task::Check => check(file),
    };
    done.unwrap_or_else(|problem| vec![problem])
}

fn derive(file: &Path) -> Result<Vec<Problem>, Problem> {
    let json = fs::read(file)?;
    let derived = derive_geometry(&json)?;
    if derived != json {
        fs::write(file, derived)?;
    }
    Ok(Vec::new())
}

fn check(file: &Path) -> Result<Vec<Problem>, Problem> {
    let json = fs::read(file)?;
    let set = read_published(&json)?;
    let mut problems: Vec<_> = set.faults().into_iter().map(Problem::from).collect();
    if !is_as_written(&json, &set) {
        problems.push(Problem::Form);
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::PublishedSet;
    use spwk_store_catalogue::api::write_published;
    use spwk_testkit::api::TestFolder;
    use spwk_testkit::api::sample_published_parts;

    use super::*;

    fn problems(task: Task, file: &Path) -> Vec<String> {
        let problems = work(task, file).into_iter();
        problems.map(|problem| problem.to_string()).collect()
    }

    #[test]
    fn a_changed_measure_is_told_until_the_geometry_is_derived_again() {
        let folder = TestFolder::new();
        let location = folder.location("example.json");
        let file = location.as_path();
        let set = PublishedSet::new(sample_published_parts()).unwrap();
        let json = String::from_utf8(write_published(&set).unwrap()).unwrap();
        fs::write(file, &json).unwrap();
        assert_eq!(problems(Task::Check, file), [""; 0]);

        let changed = json.replacen("\"value\": 360.0", "\"value\": 361.0", 1);
        assert_ne!(changed, json);
        fs::write(file, changed).unwrap();
        let expected = "Example BWL: the geometry is not the one that the measures give";
        assert_eq!(problems(Task::Check, file), [expected]);
        assert_eq!(problems(Task::Derive, file), [""; 0]);
        assert_eq!(problems(Task::Check, file), [""; 0]);
    }

    #[test]
    fn a_file_in_another_form_is_told() {
        let folder = TestFolder::new();
        let location = folder.location("example.json");
        let file = location.as_path();
        let set = PublishedSet::new(sample_published_parts()).unwrap();
        let mut json = write_published(&set).unwrap();
        json.push(b'\n');
        fs::write(file, json).unwrap();
        assert_eq!(problems(Task::Check, file).len(), 1);
        fs::remove_file(file).unwrap();
        assert_eq!(problems(Task::Derive, file).len(), 1);
    }
}
