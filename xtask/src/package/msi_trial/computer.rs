// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What an installer changes on a computer, read and changed with the tools of Windows.

use std::collections::BTreeSet;
use std::env;
use std::env::VarError;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Output;

use crate::folder;
use crate::package::msi_trial::TrialError;
use crate::package::msi_trial::traces;

const ENVIRONMENT: &str = r"HKCU\Environment";
const PATH: &str = "Path";
/// Where an installer writes keys whose names Windows Installer chooses.
const INSTALLER_KEYS: [&str; 3] = [
    r"HKCU\Software\Classes",
    r"HKCU\Software\Microsoft\Installer",
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall",
];
/// `ERROR_INSTALL_PACKAGE_OPEN_FAILED`.
const PACKAGE_NOT_OPENED: i32 = 1619;

/// Types of the registry that a `PATH` may have.
#[derive(Clone, Copy, Debug)]
pub(super) enum PathKind {
    Text,
    Expanded,
}

/// The user's folders that an installer writes to.
#[derive(Debug)]
pub(super) struct Computer {
    local_data: PathBuf,
    roaming_data: PathBuf,
    start_menu: PathBuf,
    /// Holds the logs of the installer and the exported parts of the registry.
    work: PathBuf,
}

impl Computer {
    pub(super) fn new(work: &Path) -> Result<Self, TrialError> {
        fs::create_dir_all(work)?;
        let data = PathBuf::from(variable("APPDATA")?);
        Ok(Self {
            local_data: variable("LOCALAPPDATA")?.into(),
            start_menu: data.join(r"Microsoft\Windows\Start Menu\Programs"),
            roaming_data: data,
            work: work.components().collect(),
        })
    }

    pub(super) fn work(&self) -> &Path {
        &self.work
    }

    /// The folder that holds the folder of every product.
    pub(super) fn programs(&self) -> PathBuf {
        self.local_data.join("Programs")
    }

    pub(super) fn product(&self, name: &str) -> PathBuf {
        self.programs().join(name)
    }

    pub(super) fn data(&self) -> PathBuf {
        self.local_data.join("Spurwerk")
    }

    pub(super) fn shortcut(&self, name: &str) -> PathBuf {
        self.start_menu.join(format!("{name}.lnk"))
    }

    /// Runs the installer `file` without a dialog; `change` is `/i`, `/fomus` or `/x`.
    ///
    /// # Errors
    ///
    /// Windows Installer could not be started or could not open `file`. That it refused the change is no error.
    pub(super) fn change(
        &self,
        change: &str,
        file: &Path,
        properties: &[&str],
    ) -> Result<bool, TrialError> {
        // Windows Installer opens no path with `/` in it.
        let file: PathBuf = file.components().collect();
        let log = self.work.join("installer.log");
        let status = Command::new("msiexec")
            .arg(change)
            .arg(&file)
            .args(["/qn", "/norestart", "/l*v+"])
            .arg(log)
            .args(properties)
            .status()?;
        if status.code() == Some(PACKAGE_NOT_OPENED) {
            return Err(TrialError::Installer(file));
        }
        Ok(status.success())
    }

    /// The user's `PATH` as the registry holds it, with its type; empty when there is none.
    pub(super) fn path() -> Result<String, TrialError> {
        let output = registry(&[
            OsStr::new("query"),
            OsStr::new(ENVIRONMENT),
            OsStr::new("/v"),
            OsStr::new(PATH),
        ])?;
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// The bytes of every value beside the user's `PATH`, and its own, as an export of the registry.
    pub(super) fn environment(&self) -> Result<Vec<u8>, TrialError> {
        let file = self.work.join("environment.reg");
        let arguments = [
            OsStr::new("export"),
            OsStr::new(ENVIRONMENT),
            file.as_os_str(),
            OsStr::new("/y"),
        ];
        succeeded(&registry(&arguments)?)?;
        Ok(fs::read(file)?)
    }

    /// Replaces the user's `PATH`; `None` removes it.
    pub(super) fn set_path(path: Option<(PathKind, &str)>) -> Result<(), TrialError> {
        let Some((kind, path)) = path else {
            let arguments = ["delete", ENVIRONMENT, "/v", PATH, "/f"].map(OsStr::new);
            // Without a value there is nothing to delete, and the tool fails.
            registry(&arguments)?;
            return Ok(());
        };
        let kind = match kind {
            PathKind::Text => "REG_SZ",
            PathKind::Expanded => "REG_EXPAND_SZ",
        };
        let arguments = ["add", ENVIRONMENT, "/v", PATH, "/t", kind, "/d", path, "/f"];
        succeeded(&registry(&arguments.map(OsStr::new))?)
    }

    /// Every file and folder in the data folders of the user, and the keys of the registry in the
    /// places that an installer writes to, without what may stay after an uninstall.
    pub(super) fn traces(&self) -> Result<BTreeSet<String>, TrialError> {
        let mut traces = traces::files(&self.local_data, &self.data())?;
        traces.extend(traces::files(&self.roaming_data, &self.data())?);
        let software = registry(&[OsStr::new("query"), OsStr::new(r"HKCU\Software")])?;
        traces.extend(traces::keys(&String::from_utf8_lossy(&software.stdout)));
        for key in INSTALLER_KEYS {
            // A key that does not exist lists nothing.
            let output = registry(&["query", key, "/s"].map(OsStr::new))?;
            traces.extend(traces::keys(&String::from_utf8_lossy(&output.stdout)));
        }
        Ok(traces)
    }

    /// Whether the user's registry has the key `Software\<name>`.
    pub(super) fn has_key(name: &str) -> Result<bool, TrialError> {
        let key = format!(r"HKCU\Software\{name}");
        let output = registry(&[OsStr::new("query"), OsStr::new(&key)])?;
        Ok(output.status.success())
    }
}

/// The access rights of `path`.
pub(super) fn permissions(path: &Path) -> Result<Vec<u8>, TrialError> {
    let output = Command::new("icacls").arg(path).output()?;
    succeeded(&output)?;
    Ok(output.stdout)
}

/// The files below `folder` with their content; none when it does not exist.
pub(super) fn content(folder: &Path) -> Result<Vec<(String, Vec<u8>)>, TrialError> {
    if !folder.exists() {
        return Ok(Vec::new());
    }
    let files = folder::files(folder)?.into_iter();
    let files = files.map(|(name, path)| fs::read(path).map(|content| (name, content)));
    Ok(files.collect::<Result<_, io::Error>>()?)
}

pub(super) fn variable(name: &'static str) -> Result<String, TrialError> {
    env::var(name).map_err(|source: VarError| TrialError::Variable { name, source })
}

fn registry(arguments: &[&OsStr]) -> Result<Output, TrialError> {
    Ok(Command::new("reg").args(arguments).output()?)
}

fn succeeded(output: &Output) -> Result<(), TrialError> {
    if output.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(TrialError::Tool(message))
}
