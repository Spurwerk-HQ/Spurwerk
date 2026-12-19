// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the spike was started: as a plain program, or from an AppImage that the runtime mounted or
//! extracted.

use std::fmt;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::mounts;
use crate::report::Report;
use crate::system::env_path;

/// Name of the file the write probe tries to create in the AppImage's program folder.
const WRITE_PROBE: &str = ".spwk-spike-write-probe";

/// How the program was started.
#[derive(Clone, Copy)]
enum Kind {
    /// Not from an AppImage, also when `APPIMAGE` was inherited from another process.
    Plain,
    /// From an AppImage whose payload the runtime mounted through FUSE.
    Mounted,
    /// From an AppImage whose payload the runtime extracted into a folder.
    Extracted,
}

impl fmt::Display for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Kind::Plain => "plain",
            Kind::Mounted => "appimage-mounted",
            Kind::Extracted => "appimage-extracted",
        })
    }
}

/// The program, the AppImage it came from and the folder the runtime made for it.
pub struct Launch {
    exe: Option<PathBuf>,
    appimage: Option<PathBuf>,
    appdir: Option<PathBuf>,
    kind: Kind,
}

/// Detects the launch from the running executable and the runtime's `APPIMAGE` and `APPDIR`.
///
/// `APPIMAGE` counts only when the executable lies inside `APPDIR`, so a value inherited from
/// another AppImage does not make a plain program portable.
pub fn detect() -> Launch {
    let exe = std::env::current_exe()
        .ok()
        .and_then(|path| path.canonicalize().ok());
    let appimage = env_path("APPIMAGE");
    let appdir = env_path("APPDIR").and_then(|path| path.canonicalize().ok());
    let inside = match (&exe, &appdir) {
        (Some(exe), Some(appdir)) => exe.starts_with(appdir),
        _ => false,
    };
    let kind = match &appdir {
        Some(appdir) if inside && appimage.is_some() => {
            let on_fuse = mounts::filesystem_of(appdir).is_some_and(|fs| fs.starts_with("fuse"));
            if on_fuse {
                Kind::Mounted
            } else {
                Kind::Extracted
            }
        }
        _ => Kind::Plain,
    };
    Launch {
        exe,
        appimage,
        appdir,
        kind,
    }
}

impl Launch {
    /// The folder whose `spurwerk.portable` marker selects the portable data folder: the folder
    /// of the AppImage file when started from one, otherwise the program's own folder.
    pub fn program_folder(&self) -> Option<&Path> {
        let program = match self.kind {
            Kind::Plain => self.exe.as_deref(),
            Kind::Mounted | Kind::Extracted => self.appimage.as_deref(),
        };
        program.and_then(Path::parent)
    }

    /// Adds the launch kind, the paths and, inside an AppImage, the facts about `APPDIR`.
    pub fn add_to(&self, report: &mut Report) {
        report.add("launch", self.kind);
        report.add_path("exe", self.exe.as_deref());
        report.add_path("program_folder", self.program_folder());
        let inherited = matches!(self.kind, Kind::Plain) && self.appimage.is_some();
        report.add("appimage_variable_ignored", inherited);
        if matches!(self.kind, Kind::Plain) {
            return;
        }
        let Some(appdir) = self.appdir.as_deref() else {
            return;
        };
        let filesystem = mounts::filesystem_of(appdir);
        report.add(
            "appdir_filesystem",
            filesystem.as_deref().unwrap_or("unknown"),
        );
        match fs::metadata(appdir) {
            Ok(metadata) => {
                report.add(
                    "appdir_mode",
                    format_args!("{:04o}", metadata.permissions().mode() & 0o7777),
                );
                report.add("appdir_owner_uid", metadata.uid());
            }
            Err(error) => report.add("appdir_mode", format_args!("unknown ({error})")),
        }
        report.add("appdir_write", write_probe(appdir));
    }
}

/// Tries to create and remove a file in `folder` and describes the outcome.
fn write_probe(folder: &Path) -> String {
    let probe = folder.join(WRITE_PROBE);
    match fs::write(&probe, b"probe\n") {
        Ok(()) => match fs::remove_file(&probe) {
            Ok(()) => "written".to_owned(),
            Err(error) => format!("written, not removed ({error})"),
        },
        Err(error) => format!("refused ({error})"),
    }
}
