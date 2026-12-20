// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for O-49 and O-90: what the Flatpak permissions of ADR-0014 rule 3 allow.
//!
//! Never merged. Every command appends its lines to `spike-log.txt` in the data root and prints
//! them. Usage: `spwk-spike-flatpak <command> [arguments]`, with the commands of [`USAGE`].

mod a11y;
mod failure;
mod files;
mod gui;
mod log;
mod persist;
mod portal;
mod sandbox;
mod settings;
mod state;

use std::path::PathBuf;
use std::process::ExitCode;

use failure::Failure;
use log::Log;
use state::Kind;

const USAGE: &str = "commands: env | a11y-bus | open-project | save-as | save | reopen | \
    choose-backup | backup | choose-import | import | open-arg <path>... | persist | \
    open-in <host folder> | settings | watch-settings <seconds> | gui <seconds>";

/// Backups kept in the chosen folder; older ones are deleted, as ADR-0015 rule 7 sets a count.
const BACKUPS_KEPT: usize = 2;

/// The folder the app writes to: `$XDG_DATA_HOME`, which Flatpak points into
/// `~/.var/app/<app-id>/data`.
fn data_root() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
        })
        .unwrap_or_else(|| PathBuf::from("."))
        .join("spwk-spike-flatpak")
}

fn seconds(arg: Option<&String>) -> Result<u64, Failure> {
    arg.and_then(|s| s.parse().ok())
        .ok_or(Failure::Usage("expected a number of seconds"))
}

fn run(command: &str, rest: &[String], log: &Log, root: &PathBuf) -> Result<(), Failure> {
    let mut entries = state::State::load(root);
    match command {
        "env" => sandbox::report(log),
        "a11y-bus" => a11y::report(log),
        "open-project" => {
            for path in portal::open(log, "Open Project", portal::Pick::ProjectFile, None)? {
                files::report_read(log, &path);
                entries.add(log, Kind::Project, path);
            }
            entries.save(log)
        }
        "save-as" => {
            let path = portal::save_as(log, "spike-save-as.spwk")?;
            files::atomic_write(log, &path, &files::project_content("save-as"))?;
            entries.add(log, Kind::Project, path);
            entries.save(log)
        }
        "save" => {
            for path in entries.paths(Kind::Project) {
                if files::atomic_write(log, &path, &files::project_content("save")).is_ok() {
                    files::report_read(log, &path);
                }
            }
            Ok(())
        }
        "reopen" => {
            for (kind, path) in entries.all() {
                log.line(format!("recorded {kind}: {}", path.display()));
                portal::report_host_path(log, &path);
                match kind {
                    Kind::Project => files::report_read(log, &path),
                    Kind::Backup | Kind::Import => files::report_listing(log, &path),
                }
            }
            Ok(())
        }
        "choose-backup" => {
            for path in portal::open(log, "Choose backup folder", portal::Pick::Folder, None)? {
                files::report_listing(log, &path);
                entries.add(log, Kind::Backup, path);
            }
            entries.save(log)
        }
        "backup" => {
            for folder in entries.paths(Kind::Backup) {
                let _ = files::backup(log, &folder, BACKUPS_KEPT);
            }
            Ok(())
        }
        "choose-import" => {
            for path in portal::open(log, "Choose import folders", portal::Pick::Folders, None)? {
                entries.add(log, Kind::Import, path);
            }
            entries.save(log)
        }
        "import" => {
            for folder in entries.paths(Kind::Import) {
                files::import_walk(log, &folder);
            }
            Ok(())
        }
        "open-arg" => {
            for arg in rest {
                let path = PathBuf::from(arg);
                portal::report_host_path(log, &path);
                files::report_read(log, &path);
                entries.add(log, Kind::Project, path);
            }
            entries.save(log)
        }
        "persist" => {
            for path in entries.paths(Kind::Project) {
                persist::try_all(log, &path);
            }
            Ok(())
        }
        "open-in" => {
            let folder = rest
                .first()
                .map(PathBuf::from)
                .ok_or(Failure::Usage("expected a host folder"))?;
            for path in portal::open(log, "Open Project", portal::Pick::ProjectFile, Some(&folder))?
            {
                files::report_read(log, &path);
                entries.add(log, Kind::Project, path);
            }
            entries.save(log)
        }
        "settings" => settings::report(log),
        "watch-settings" => settings::watch(log, seconds(rest.first())?),
        "gui" => gui::run(log, seconds(rest.first())?),
        _ => Err(Failure::Usage(USAGE)),
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let rest: Vec<String> = args.collect();
    let root = data_root();
    let log = Log::open(&root);
    log.line(format!("== {command} {}", rest.join(" ")));
    match run(&command, &rest, &log, &root) {
        Ok(()) => {
            log.line(format!("== {command}: ok"));
            ExitCode::SUCCESS
        }
        Err(failure) => {
            log.line(format!("== {command}: {failure}"));
            ExitCode::FAILURE
        }
    }
}
