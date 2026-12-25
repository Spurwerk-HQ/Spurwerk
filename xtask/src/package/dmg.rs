// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The disk image for macOS (ADR-0035 rule 3).

use std::env::consts;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

use crate::guide;
use crate::package::PackageError;
use crate::package::app_bundle;
use crate::package::app_icon::AppIcon;
use crate::package::at;
use crate::package::notices::Dependencies;
use crate::package::package_folder;
use crate::package::read;
use crate::package::tree::Tree;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// The folder whose content becomes the disk image; Git ignores it.
const TREE_FOLDER: &str = "out/dmg";
/// The images of the icon, whose ending `iconutil` asks for.
const ICON_FOLDER: &str = "out/Spurwerk.iconset";
const ICON_FILE: &str = "out/Spurwerk.icns";
/// What the volume is called while it is open.
const VOLUME: &str = "Spurwerk";
/// The sides in points that an icon has on macOS, each also with two pixels per point.
const ICON_SIDES: [u16; 5] = [16, 32, 128, 256, 512];

/// Builds the user guide and both programs and packs them as an app into a disk image, then names
/// the file.
pub(crate) fn build(
    repository: &Repository,
    out: &mut impl Write,
) -> Result<Verdict, PackageError> {
    if !cfg!(target_os = "macos") {
        return Err(PackageError::Platform("macOS"));
    }
    if guide::build(repository, out)? == Verdict::Failed {
        return Ok(Verdict::Failed);
    }
    let dependencies = Dependencies::load(repository)?;
    let icon = icon(repository)?;
    let tree = Tree::new(repository.root().join(TREE_FOLDER))?;
    for file in &app_bundle::files(repository, &dependencies, icon)? {
        tree.write(file)?;
    }
    // The user drags the app onto it.
    tree.link("Applications", "/Applications")?;

    let name = name(dependencies.version(), consts::ARCH);
    let file = package_folder(repository)?.join(name);
    run(
        Command::new("hdiutil")
            .args(["create", "-ov", "-fs", "HFS+", "-format", "UDZO"])
            .args(["-volname", VOLUME, "-srcfolder"])
            .arg(tree.root())
            .arg(&file),
        "hdiutil",
    )?;
    writeln!(out, "{}", file.display()).map_err(PackageError::Output)?;
    Ok(Verdict::Passed)
}

/// Draws the app icon in every size and lets Apple's own tool pack it.
fn icon(repository: &Repository) -> Result<Vec<u8>, PackageError> {
    let master = AppIcon::load(repository)?;
    let folder = repository.root().join(ICON_FOLDER);
    fs::create_dir_all(&folder).map_err(at(&folder))?;
    for (name, side) in ICON_SIDES.into_iter().flat_map(icon_files) {
        let path = folder.join(name);
        fs::write(&path, master.png(side)?).map_err(at(&path))?;
    }
    let file: PathBuf = repository.root().join(ICON_FILE);
    run(
        Command::new("iconutil")
            .args(["--convert", "icns", "--output"])
            .args([&file, &folder]),
        "iconutil",
    )?;
    read(&file)
}

/// The two files for an icon with a side of `points`, with their sides in pixels.
fn icon_files(points: u16) -> [(String, u16); 2] {
    let name = format!("icon_{points}x{points}");
    [
        (format!("{name}.png"), points),
        (format!("{name}@2x.png"), 2 * points),
    ]
}

fn run(command: &mut Command, program: &'static str) -> Result<(), PackageError> {
    let status = command
        .status()
        .map_err(|source| PackageError::Start { program, source })?;
    if status.success() {
        Ok(())
    } else {
        Err(PackageError::Failed(program))
    }
}

fn name(version: &str, architecture: &str) -> String {
    format!("Spurwerk-{version}-{architecture}.dmg")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_has_the_version_and_the_architecture() {
        let expected = "Spurwerk-1.0.0-beta.2-aarch64.dmg";
        assert_eq!(name("1.0.0-beta.2", "aarch64"), expected);
    }

    #[test]
    fn a_dense_display_gets_twice_the_pixels() {
        let [plain, dense] = icon_files(128);
        assert_eq!(plain, ("icon_128x128.png".to_owned(), 128));
        assert_eq!(dense, ("icon_128x128@2x.png".to_owned(), 256));
    }
}
