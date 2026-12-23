// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Starts the programs of a portable version where every file they write can be seen.

use std::env;
use std::fs;
use std::fs::File;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process;
use std::process::Command;
use std::process::ExitStatus;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use zip::ZipArchive;
use zip::result::ZipError;

use crate::guide;

use super::portable::GUIDE;
use super::portable::HEADLESS_PROGRAM;
use super::portable::PROGRAM_FOLDER;
use super::portable::WINDOW_PROGRAM;

/// How long the window has to stay open to count as started.
const WINDOW_TIME: Duration = Duration::from_secs(15);
const POLL: Duration = Duration::from_millis(100);
/// What the portable version creates beside its programs (ADR-0015 rule 4).
const DATA_FOLDER: &str = "spurwerk-data";
/// Where an installation keeps its data, below `LOCALAPPDATA`.
const INSTALLED_DATA: &str = "Spurwerk";
/// Variables that name folders of the user, which lead a program that uses them into the trial.
const USER_FOLDERS: [&str; 5] = ["APPDATA", "LOCALAPPDATA", "TEMP", "TMP", "USERPROFILE"];

/// Folders of the shader caches of Direct3D and of the graphics drivers.
const SHADER_CACHES: [&str; 5] = ["D3DSCache", "DXCache", "DxcCache", "GLCache", "VkCache"];

/// Why the trial could not run.
#[derive(Debug, thiserror::Error)]
pub(crate) enum TrialError {
    #[error("the trial could not use its files: {0}")]
    File(#[from] io::Error),
    #[error("the package could not be unpacked: {0}")]
    Unpack(#[from] ZipError),
}

/// The folders of one trial, removed at its end.
struct Trial {
    root: PathBuf,
}

impl Trial {
    fn new() -> io::Result<Self> {
        let root = env::temp_dir().join(format!("spwk-trial-{}", process::id()));
        fs::create_dir(&root)?;
        let trial = Self { root };
        fs::create_dir(trial.user())?;
        Ok(trial)
    }

    /// Stands for the folders of the user and is the folder that the programs start in.
    fn user(&self) -> PathBuf {
        self.root.join("user")
    }

    fn programs(&self) -> PathBuf {
        self.root.join(PROGRAM_FOLDER)
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(self.programs().join(program));
        command
            .current_dir(self.user())
            .env_remove("SPWK_DATA_ROOT");
        for variable in USER_FOLDERS {
            command.env(variable, self.user());
        }
        command
    }
}

impl Drop for Trial {
    fn drop(&mut self) {
        // What a program still holds stays among the temporary files.
        let _removed = fs::remove_dir_all(&self.root);
    }
}

/// Unpacks `package`, starts both programs and describes everything that is wrong.
pub(super) fn run(package: &Path) -> Result<Vec<String>, TrialError> {
    let trial = Trial::new()?;
    ZipArchive::new(File::open(package)?)?.extract(&trial.root)?;
    let before = names(&trial.programs())?;
    let installed =
        env::var_os("LOCALAPPDATA").map(|folder| Path::new(&folder).join(INSTALLED_DATA));
    let was_installed = installed.as_deref().is_some_and(Path::exists);

    let mut problems = Vec::new();
    for language in guide::LANGUAGES {
        if !trial.programs().join(GUIDE).join(language).is_dir() {
            problems.push(format!("the user guide is missing in {language}"));
        }
    }
    let output = trial.command(HEADLESS_PROGRAM).output()?;
    if !output.status.success() {
        let text = String::from_utf8_lossy(&output.stderr);
        problems.push(format!("{HEADLESS_PROGRAM} failed: {}", text.trim()));
    }
    if let Some(status) = open_window(&mut trial.command(WINDOW_PROGRAM))? {
        problems.push(format!("{WINDOW_PROGRAM} ended by itself with {status}"));
    }

    if !was_installed && installed.as_deref().is_some_and(Path::exists) {
        problems.push("a program created the data folder of an installation".to_owned());
    }
    let after = names(&trial.programs())?;
    problems.extend(changes(&before, &after));
    for file in files(&trial.user())? {
        if !is_shader_cache(&file) {
            let file = file.display();
            problems.push(format!("a program wrote {file}"));
        }
    }
    Ok(problems)
}

/// What the programs did to their own folder other than creating the data folder.
fn changes(before: &[String], after: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    if !after.iter().any(|name| name == DATA_FOLDER) {
        problems.push(format!("the programs created no {DATA_FOLDER}"));
    }
    let new = after.iter().filter(|name| !before.contains(name));
    for name in new.filter(|name| *name != DATA_FOLDER) {
        problems.push(format!("a program wrote {name} beside the programs"));
    }
    problems
}

/// Runs a program with a window for a while. Its exit status is a sign that it failed.
fn open_window(command: &mut Command) -> io::Result<Option<ExitStatus>> {
    let mut program = command.spawn()?;
    let end = Instant::now() + WINDOW_TIME;
    while Instant::now() < end {
        if let Some(status) = program.try_wait()? {
            return Ok(Some(status));
        }
        thread::sleep(POLL);
    }
    program.kill()?;
    program.wait()?;
    Ok(None)
}

/// The files in `folder` and in every folder below it.
fn files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                folders.push(entry.path());
            } else {
                files.push(entry.path());
            }
        }
    }
    Ok(files)
}

/// Whether the graphics driver wrote `file` on its own, which no program can prevent.
fn is_shader_cache(file: &Path) -> bool {
    file.components()
        .any(|part| SHADER_CACHES.iter().any(|cache| part.as_os_str() == *cache))
}

fn names(folder: &Path) -> io::Result<Vec<String>> {
    let entries = fs::read_dir(folder)?;
    entries
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().copied().map(str::to_owned).collect()
    }

    #[test]
    fn only_a_shader_cache_is_no_file_of_the_programs() {
        assert!(is_shader_cache(Path::new("local/NVIDIA/DXCache/1.nvph")));
        assert!(!is_shader_cache(Path::new("local/Spurwerk/DXCache.toml")));
    }

    #[test]
    fn only_the_data_folder_may_appear() {
        let before = names(&["spurwerk.exe"]);
        let good = names(&["spurwerk.exe", "spurwerk-data"]);
        assert_eq!(changes(&before, &good), [""; 0]);
        let bad = names(&["spurwerk.exe", "trace.log"]);
        assert_eq!(
            changes(&before, &bad),
            [
                "the programs created no spurwerk-data",
                "a program wrote trace.log beside the programs"
            ]
        );
    }
}
