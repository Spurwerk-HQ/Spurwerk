// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where a package keeps the user guide and the Catalogue data (ADR-0019 rule 4, ADR-0054 rule 10).

use std::env;
use std::path::Path;
use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;

/// Where Linux keeps the guide, among the only shared files that Firefox as a Snap reads.
const LINUX_DOCUMENTATION: &str = "share/doc/spurwerk";

/// Where Linux keeps the other shared files of the program.
const LINUX_DATA: &str = "share/spurwerk";

/// Names the folder with the user guide of this installation, which may be missing.
///
/// Returns `None` when the platform does not tell where the program is.
#[must_use]
pub fn locate_guide() -> Option<FileLocation> {
    locate("guide", LINUX_DOCUMENTATION)
}

/// Names the folder with the Catalogue data sets of this installation, which may be missing.
///
/// Returns `None` when the platform does not tell where the program is.
#[must_use]
pub fn locate_catalogue() -> Option<FileLocation> {
    locate("catalogue", LINUX_DATA)
}

fn locate(name: &str, linux_folder: &str) -> Option<FileLocation> {
    let program = env::current_exe().ok()?;
    folder_of(program.parent()?, name, linux_folder).map(FileLocation::new)
}

/// Beside the program in a package for Windows, in the resources of the bundle on macOS, in the
/// `linux_folder` of the prefix elsewhere.
fn folder_of(program_folder: &Path, name: &str, linux_folder: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(program_folder.join(name));
    }
    let shared = if cfg!(target_os = "macos") {
        "Resources"
    } else {
        linux_folder
    };
    Some(program_folder.parent()?.join(shared).join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guide_and_the_catalogue_belong_to_the_installation() {
        let folder = folder_of(Path::new("spurwerk/bin"), "guide", LINUX_DOCUMENTATION).unwrap();
        assert!(folder.starts_with("spurwerk") && folder.ends_with("guide"));
        assert!(locate_guide().is_some() && locate_catalogue().is_some());
    }
}
