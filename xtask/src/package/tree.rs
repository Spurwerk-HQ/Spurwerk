// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A folder that holds what a package installs, for the tool that packs it.

use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use crate::package::PackageError;
use crate::package::at;

const PROGRAM_MODE: u32 = 0o755;
const DATA_MODE: u32 = 0o644;

/// How a file is installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FileKind {
    Program,
    Data,
    /// Data that `gzip` packs, which adds `.gz` to its name.
    Packed,
}

/// A file with its path below the root of the package.
#[derive(Debug)]
pub(super) struct InstalledFile {
    pub(super) path: String,
    pub(super) content: Vec<u8>,
    pub(super) kind: FileKind,
}

impl InstalledFile {
    pub(super) const fn new(path: String, kind: FileKind, content: Vec<u8>) -> Self {
        Self {
            path,
            content,
            kind,
        }
    }
}

/// The files of a package below a folder that stands for the root of the system.
#[derive(Debug)]
pub(super) struct Tree {
    root: PathBuf,
}

impl Tree {
    /// Begins with an empty folder `root`; what was in it is deleted.
    pub(super) fn new(root: PathBuf) -> Result<Self, PackageError> {
        match fs::remove_dir_all(&root) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(at(&root)(error)),
            _ => Ok(Self { root }),
        }
    }

    pub(super) fn root(&self) -> &Path {
        &self.root
    }

    /// Writes `file` with permissions that do not depend on the user's own settings.
    pub(super) fn write(&self, file: &InstalledFile) -> Result<(), PackageError> {
        let path = self.root.join(&file.path);
        for folder in path
            .ancestors()
            .skip(1)
            .take_while(|one| one.starts_with(&self.root))
        {
            fs::create_dir_all(folder).map_err(at(folder))?;
            allow(folder, PROGRAM_MODE).map_err(at(folder))?;
        }
        fs::write(&path, &file.content).map_err(at(&path))?;
        let mode = match file.kind {
            FileKind::Program => PROGRAM_MODE,
            FileKind::Data | FileKind::Packed => DATA_MODE,
        };
        allow(&path, mode).map_err(at(&path))?;
        if file.kind == FileKind::Packed {
            pack(&path)?;
        }
        Ok(())
    }

    /// Creates `name` in the root as a link to the file `target` of the package.
    pub(super) fn link(&self, name: &str, target: &str) -> Result<(), PackageError> {
        let link = self.root.join(name);
        symlink(target, &link).map_err(at(&link))
    }
}

/// Replaces the file `path` with a packed one, whose name ends with `.gz` as well.
fn pack(path: &Path) -> Result<(), PackageError> {
    let program = "gzip";
    let status = Command::new(program)
        .args(["--best", "--no-name"])
        .arg(path)
        .status()
        .map_err(|source| PackageError::Start { program, source })?;
    if status.success() {
        Ok(())
    } else {
        Err(PackageError::Failed(program))
    }
}

#[cfg(unix)]
fn allow(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;

    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn allow(_path: &Path, _mode: u32) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(unix)]
fn symlink(target: &str, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(not(unix))]
fn symlink(_target: &str, _link: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
