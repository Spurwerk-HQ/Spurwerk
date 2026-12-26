// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Installs, updates, repairs and removes the MSI on a computer that is thrown away afterwards
//! (ADR-0043 rule 7).

mod computer;
mod traces;

use std::env::VarError;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::folder::FolderError;
use crate::package::msi::Installers;
use crate::package::msi_trial::computer::Computer;
use crate::package::msi_trial::computer::PathKind;
use crate::package::msi_trial::computer::content;
use crate::package::msi_trial::computer::permissions;
use crate::package::msi_trial::computer::variable;
use crate::package::windows::HEADLESS_PROGRAM;
use crate::package::windows::WINDOW_PROGRAM;

/// Allows the trial, with the number and the attempt of the workflow's run as its value.
const CONSENT: &str = "SPWK_MSI_TRIAL";
/// Long enough for the program to open its data.
const START: Duration = Duration::from_secs(15);
/// Holds a folder for the data of each pre-release, below the data of a release.
const PRE_RELEASES: &str = "pre-releases";
/// A pre-release that no build has as its own.
const OTHER_PRE_RELEASE: &str = "0.0.0-other";
const FOREIGN_FILE: &str = "note of the user.txt";

/// Why the trial could not run.
#[derive(Debug, thiserror::Error)]
pub(crate) enum TrialError {
    #[error("the trial changes PATH and the registry, so it runs on GitHub's own runners only")]
    Refused,
    #[error("the variable {name}: {source}")]
    Variable {
        name: &'static str,
        source: VarError,
    },
    #[error("the trial could not use a file or start a tool: {0}")]
    File(#[from] io::Error),
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error("Windows Installer cannot open {}", .0.display())]
    Installer(PathBuf),
    #[error("the pre-release has no folder for its data")]
    NoData,
    #[error("a tool of Windows failed: {0}")]
    Tool(String),
}

/// A trial and everything that was wrong so far.
struct Trial<'a> {
    computer: Computer,
    installers: &'a Installers,
    problems: Vec<String>,
}

/// Tries `installers` and describes everything that is wrong. `foreign` is the installer for the
/// other architecture.
pub(crate) fn run(
    installers: &Installers,
    foreign: &Path,
    work: &Path,
) -> Result<Vec<String>, TrialError> {
    check_consent()?;
    let mut trial = Trial {
        computer: Computer::new(work)?,
        installers,
        problems: Vec::new(),
    };
    trial.refusals(foreign)?;
    trial.life()?;
    trial.data()?;
    trial.data_of_others()?;
    trial.other_product()?;
    trial.existing_folder()?;
    trial.paths()?;
    Ok(trial.problems)
}

fn check_consent() -> Result<(), TrialError> {
    let run = variable("GITHUB_RUN_ID")?;
    let attempt = variable("GITHUB_RUN_ATTEMPT")?;
    let runner = variable("RUNNER_ENVIRONMENT")?;
    if allows(&variable(CONSENT)?, &run, &attempt, &runner) {
        Ok(())
    } else {
        Err(TrialError::Refused)
    }
}

/// Whether `consent` was given for this very run on a computer that GitHub throws away.
fn allows(consent: &str, run: &str, attempt: &str, runner: &str) -> bool {
    runner == "github-hosted" && !run.is_empty() && consent == format!("{run}-{attempt}")
}
impl Trial<'_> {
    fn expect(&mut self, holds: bool, problem: impl Into<String>) {
        if !holds {
            self.problems.push(problem.into());
        }
    }

    fn folder(&self) -> PathBuf {
        self.computer.product(self.installers.name)
    }

    /// Runs a change that has to succeed.
    fn change(&mut self, change: &str, file: &Path) -> Result<(), TrialError> {
        let done = self.computer.change(change, file, &[])?;
        self.expect(done, format!("`{change} {}` failed", file.display()));
        Ok(())
    }

    /// An installer that is refused leaves everything as it was.
    fn refusals(&mut self, foreign: &Path) -> Result<(), TrialError> {
        let environment = self.computer.environment()?;
        let current = &self.installers.current;
        let without_rollback = self
            .computer
            .change("/i", current, &["DISABLEROLLBACK=1"])?;
        self.expect(!without_rollback, "it installs without a way back");
        let on_foreign = self.computer.change("/i", foreign, &[])?;
        self.expect(
            !on_foreign,
            "the other architecture's installer is accepted",
        );
        let unchanged = self.computer.environment()? == environment;
        self.expect(unchanged, "a refused installer changed PATH");
        let folder = self.folder();
        self.expect(!folder.exists(), "a refused installer left its folder");
        Ok(())
    }

    /// Install, repair, a failed update, an update, a refused downgrade and the uninstall.
    fn life(&mut self) -> Result<(), TrialError> {
        let installers = self.installers;
        let folder = self.folder();
        let environment = self.computer.environment()?;
        let traces = self.computer.traces()?;

        self.change("/i", &installers.current)?;
        self.expect_installed()?;
        let data = self.write_data()?;

        let installed = content(&folder)?;
        fs::remove_file(folder.join(WINDOW_PROGRAM))?;
        self.change("/fomus", &installers.current)?;
        let repaired = content(&folder)? == installed;
        self.expect(repaired, "the repair does not bring a deleted program back");

        let rights = permissions(&folder)?;
        let path = Computer::path()?;
        let failed = self.computer.change("/i", &installers.probe, &[])?;
        self.expect(!failed, "an update that has to fail succeeds");
        let restored = content(&folder)? == installed && Computer::path()? == path;
        self.expect(restored, "a failed update changed the programs or PATH");

        self.change("/i", &installers.next)?;
        self.expect_installed()?;
        let kept = permissions(&folder)? == rights && Computer::path()? == path;
        self.expect(kept, "an update changed the folder's permissions or PATH");
        let kept = content(&self.computer.data())? == data;
        self.expect(kept, "an update changed the user's data");
        let downgraded = self.computer.change("/i", &installers.current, &[])?;
        self.expect(!downgraded, "an older version replaces a newer one");
        self.expect_installed()?;

        self.change("/x", &installers.next)?;
        self.expect_removed()?;
        let restored = self.computer.environment()? == environment;
        self.expect(restored, "the uninstall does not restore PATH");
        self.expect_no_data();
        for leftover in self.computer.traces()?.difference(&traces) {
            self.expect(false, format!("the uninstall leaves {leftover}"));
        }
        Ok(())
    }

    /// Runs the installed program without a window and returns the data that it leaves.
    fn write_data(&mut self) -> Result<Vec<(String, Vec<u8>)>, TrialError> {
        let headless = Command::new(self.folder().join(HEADLESS_PROGRAM)).output()?;
        let text = String::from_utf8_lossy(&headless.stderr).into_owned();
        self.expect(
            headless.status.success(),
            format!("{HEADLESS_PROGRAM}: {text}"),
        );
        let data = content(&self.computer.data())?;
        self.expect(!data.is_empty(), "the program wrote no data");
        Ok(data)
    }

    fn expect_no_data(&mut self) {
        let gone = !self.computer.data().exists();
        self.expect(gone, "the uninstall leaves the data of the user");
    }

    /// Data in use stop the uninstall, a property keeps them, and otherwise they go.
    fn data(&mut self) -> Result<(), TrialError> {
        let installers = self.installers;
        self.change("/i", &installers.current)?;
        self.write_data()?;
        // Windows Installer would close a program that runs from the installation.
        let copy = self.computer.work().join(WINDOW_PROGRAM);
        fs::copy(self.folder().join(WINDOW_PROGRAM), &copy)?;
        let mut program = Command::new(copy).spawn()?;
        thread::sleep(START);
        let removed = self.computer.change("/x", &installers.current, &[]);
        program.kill()?;
        program.wait()?;
        self.expect(!removed?, "an uninstall deletes data that a program uses");
        self.expect_installed()?;

        let data = content(&self.computer.data())?;
        self.expect(!data.is_empty(), "a stopped uninstall deleted the data");
        let keep = ["SPURWERK_KEEP_DATA=1"];
        let removed = self.computer.change("/x", &installers.current, &keep)?;
        self.expect(removed, "the uninstall that keeps the data failed");
        self.expect_removed()?;
        let kept = content(&self.computer.data())? == data;
        self.expect(kept, "the uninstall changed data that it has to keep");

        self.change("/i", &installers.current)?;
        self.change("/x", &installers.current)?;
        self.expect_no_data();
        Ok(())
    }

    /// The uninstall of a pre-release keeps the data of a release and of another pre-release.
    fn data_of_others(&mut self) -> Result<(), TrialError> {
        let installers = self.installers;
        self.change("/i", &installers.current)?;
        self.write_data()?;
        let release = self.computer.data();
        let pre_releases = release.join(PRE_RELEASES);
        if !pre_releases.is_dir() {
            // The installer holds a release, whose uninstall deletes the whole folder.
            return self.change("/x", &installers.current);
        }
        let own = fs::read_dir(&pre_releases)?
            .next()
            .ok_or(TrialError::NoData)??
            .path();
        let written = content(&own)?;
        let other = pre_releases.join(OTHER_PRE_RELEASE);
        for (name, bytes) in &written {
            for folder in [&release, &other] {
                let file = folder.join(name);
                if let Some(around) = file.parent() {
                    fs::create_dir_all(around)?;
                }
                fs::write(file, bytes)?;
            }
        }
        self.change("/x", &installers.current)?;
        self.expect(!own.exists(), "the uninstall leaves its own data");
        let kept = content(&other)? == written;
        self.expect(
            kept,
            "the uninstall changed the data of another pre-release",
        );
        fs::remove_dir_all(&pre_releases)?;
        let kept = content(&release)? == written;
        self.expect(kept, "the uninstall changed the data of a release");
        fs::remove_dir_all(&release)?;
        Ok(())
    }

    fn expect_installed(&mut self) -> Result<(), TrialError> {
        let name = self.installers.name;
        let folder = self.folder();
        for program in [WINDOW_PROGRAM, HEADLESS_PROGRAM] {
            let exists = folder.join(program).is_file();
            self.expect(exists, format!("{program} is not installed"));
        }
        let in_path = Computer::path()?.contains(&*folder.to_string_lossy());
        self.expect(in_path, "PATH does not name the folder");
        let shortcut = self.computer.shortcut(name).is_file();
        self.expect(shortcut, "the Start menu has no entry");
        Ok(())
    }

    /// Nothing stays but the journal of the `PATH` helper (ADR-0043 rule 4).
    fn expect_removed(&mut self) -> Result<(), TrialError> {
        let name = self.installers.name;
        let folder = self.folder();
        self.expect(!folder.exists(), "the uninstall leaves the folder");
        let programs = self.computer.programs();
        let empty = programs.is_dir() && fs::read_dir(programs)?.next().is_none();
        self.expect(!empty, "the uninstall leaves the empty folder above");
        let key = Computer::has_key(self.installers.id)?;
        self.expect(!key, "the uninstall leaves its key in the registry");
        let shortcut = self.computer.shortcut(name).exists();
        self.expect(
            !shortcut,
            "the uninstall leaves the entry in the Start menu",
        );
        Ok(())
    }

    /// Release and pre-release live beside each other.
    fn other_product(&mut self) -> Result<(), TrialError> {
        let installers = self.installers;
        self.change("/i", &installers.current)?;
        let installed = content(&self.folder())?;
        let environment = self.computer.environment()?;
        self.change("/i", &installers.other)?;
        self.change("/x", &installers.other)?;
        let kept = content(&self.folder())? == installed;
        self.expect(kept, "removing the other product changed the programs");
        let kept = self.computer.environment()? == environment;
        self.expect(kept, "removing the other product changed PATH");
        self.expect_installed()?;
        self.change("/x", &installers.current)
    }

    /// A folder that was there before goes when it is empty and stays with a file of the user.
    fn existing_folder(&mut self) -> Result<(), TrialError> {
        let folder = self.folder();
        fs::create_dir_all(&folder)?;
        self.change("/i", &self.installers.current)?;
        self.change("/x", &self.installers.current)?;
        self.expect_removed()?;

        fs::create_dir_all(&folder)?;
        fs::write(folder.join(FOREIGN_FILE), FOREIGN_FILE)?;
        let before = content(&folder)?;
        let rights = permissions(&folder)?;
        self.change("/i", &self.installers.current)?;
        self.change("/x", &self.installers.current)?;
        let kept = content(&folder)? == before && permissions(&folder)? == rights;
        self.expect(
            kept,
            "the uninstall changed a folder with a file of the user",
        );
        fs::remove_dir_all(&folder)?;
        Ok(())
    }

    /// Every form of `PATH` is the same again after the uninstall, to the byte.
    fn paths(&mut self) -> Result<(), TrialError> {
        // The helper compares entries with the separator that Windows Installer adds.
        let own = format!(r"C:\one;{}\;C:\two", self.folder().display());
        for path in [
            None,
            Some((PathKind::Expanded, "")),
            Some((PathKind::Text, r"C:\one")),
            Some((PathKind::Expanded, r"%USERPROFILE%\bin;C:\one")),
            Some((PathKind::Expanded, r";C:\one;;C:\two;")),
            Some((PathKind::Expanded, own.as_str())),
        ] {
            Computer::set_path(path)?;
            let environment = self.computer.environment()?;
            self.change("/i", &self.installers.current)?;
            self.expect_installed()?;
            self.change("/x", &self.installers.current)?;
            let restored = self.computer.environment()? == environment;
            self.expect(restored, format!("the uninstall does not restore {path:?}"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_consent_for_this_run_on_a_hosted_runner_counts() {
        assert!(allows("7-1", "7", "1", "github-hosted"));
        assert!(!allows("7-1", "7", "2", "github-hosted"));
        assert!(!allows("7-1", "7", "1", "self-hosted"));
        assert!(!allows("-", "", "", "github-hosted"));
        assert!(!allows("yes", "7", "1", "github-hosted"));
    }
}
