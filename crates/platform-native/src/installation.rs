// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where a package keeps the user guide and the Catalogue data (ADR-0019 rule 4, ADR-0054 rule 10).

use std::env;
use std::path::Path;
use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;

/// Names the folder with the user guide of this installation, which may be missing.
///
/// Returns `None` when the platform does not tell where the program is.
#[must_use]
pub fn locate_guide() -> Option<FileLocation> {
    locate("guide")
}

/// Names the folder with the Catalogue data sets of this installation, which may be missing.
///
/// Returns `None` when the platform does not tell where the program is.
#[must_use]
pub fn locate_catalogue() -> Option<FileLocation> {
    locate("catalogue")
}

fn locate(name: &str) -> Option<FileLocation> {
    let program = env::current_exe().ok()?;
    folder_of(program.parent()?, name).map(FileLocation::new)
}

/// Beside the program in a package for Windows, in the resources of the bundle on macOS, in the
/// shared data elsewhere.
fn folder_of(program_folder: &Path, name: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(program_folder.join(name));
    }
    let shared = if cfg!(target_os = "macos") {
        "Resources"
    } else {
        "share/spurwerk"
    };
    Some(program_folder.parent()?.join(shared).join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guide_and_the_catalogue_belong_to_the_installation() {
        let folder = folder_of(Path::new("spurwerk/bin"), "guide").unwrap();
        assert!(folder.starts_with("spurwerk") && folder.ends_with("guide"));
        assert!(locate_guide().is_some() && locate_catalogue().is_some());
    }
}
