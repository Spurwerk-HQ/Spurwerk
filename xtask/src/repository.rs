// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The repository's root and its files.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::string::FromUtf8Error;

/// Why the repository could not be read.
#[derive(Debug, thiserror::Error)]
pub(crate) enum RepositoryError {
    #[error("`git` could not run: {0}")]
    StartGit(#[source] io::Error),
    #[error("`git {command}` failed: {message}")]
    Git { command: String, message: String },
    #[error("the output of `git` is not UTF-8: {0}")]
    GitOutput(#[source] FromUtf8Error),
    #[error("{file} could not be read: {source}")]
    ReadFile { file: String, source: io::Error },
}

/// The checkout this program was built from.
#[derive(Debug)]
pub(crate) struct Repository {
    root: PathBuf,
}

impl Repository {
    /// The checkout that holds this crate.
    pub(crate) fn of_this_crate() -> Self {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        Self {
            root: manifest_dir.parent().unwrap_or(manifest_dir).to_path_buf(),
        }
    }

    /// The checkout at `root`.
    #[cfg(test)]
    pub(crate) fn at(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// The folder of the file at `path` relative to the root, with `/` as separator and at the end.
    pub(crate) fn folder_of(&self, path: &Path) -> String {
        let folder = path.parent().unwrap_or(path);
        let folder = folder.strip_prefix(&self.root).unwrap_or(folder);
        let mut relative = folder.to_string_lossy().replace('\\', "/");
        relative.push('/');
        relative
    }

    /// Paths of the tracked files and of new files that are not ignored, with `/` as separator.
    pub(crate) fn files(&self) -> Result<Vec<String>, RepositoryError> {
        let names = self.git(&[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])?;
        // A tracked file that was deleted but not committed is still listed.
        let exists = |name: &&str| !name.is_empty() && self.root.join(name).is_file();
        Ok(names
            .split('\0')
            .filter(exists)
            .map(str::to_owned)
            .collect())
    }

    /// What `git` prints when called with `arguments` in the root.
    pub(crate) fn git(&self, arguments: &[&str]) -> Result<String, RepositoryError> {
        let output = Command::new("git")
            .args(arguments)
            .current_dir(&self.root)
            .output()
            .map_err(RepositoryError::StartGit)?;
        if !output.status.success() {
            return Err(RepositoryError::Git {
                command: arguments.join(" "),
                message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }
        String::from_utf8(output.stdout).map_err(RepositoryError::GitOutput)
    }

    /// The text of the file at `path`, relative to the root.
    pub(crate) fn read(&self, path: &str) -> Result<String, RepositoryError> {
        fs::read_to_string(self.root.join(path)).map_err(|source| RepositoryError::ReadFile {
            file: path.to_owned(),
            source,
        })
    }
}

/// The Cargo that runs this program, called in the repository's root.
pub(crate) fn cargo_command(repository: &Repository) -> Command {
    let program = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let mut command = Command::new(program);
    command.current_dir(repository.root());
    command
}
