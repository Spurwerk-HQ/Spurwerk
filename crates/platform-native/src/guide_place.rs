// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where a package keeps the user guide (ADR-0019 rule 4).

use std::env;
use std::path::Path;
use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;

/// Names the folder with the user guide of this installation, which may be missing.
///
/// Returns `None` when the platform does not tell where the program is.
#[must_use]
pub fn locate_guide() -> Option<FileLocation> {
    let program = env::current_exe().ok()?;
    guide_of(program.parent()?).map(FileLocation::new)
}

/// Beside the program in a package for Windows, in the resources of the bundle on macOS, in the
/// documentation elsewhere, the only shared data that Firefox as a Snap reads.
fn guide_of(program_folder: &Path) -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(program_folder.join("guide"));
    }
    let folder = if cfg!(target_os = "macos") {
        "Resources/guide"
    } else {
        "share/doc/spurwerk/guide"
    };
    Some(program_folder.parent()?.join(folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guide_belongs_to_the_installation() {
        let folder = guide_of(Path::new("spurwerk/bin")).unwrap();
        assert!(folder.starts_with("spurwerk") && folder.ends_with("guide"));
        assert!(locate_guide().is_some());
    }
}
