// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the `AppImage` holds (ADR-0014 rule 3, ADR-0035 rule 4).

use std::env::consts;
use std::fs;
use std::io::Write;

use crate::guide;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::at;
use crate::package::linux;
use crate::package::notices::Dependencies;
use crate::package::tree::Tree;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// The folder that `appimagetool` packs; Git ignores it.
const TREE_FOLDER: &str = "out/appimage";
/// The file with the name of the package, for the tool that writes it.
const NAME_FILE: &str = "out/appimage-name";
/// What the runtime starts.
const ENTRY_POINT: &str = "AppRun";

/// Builds the user guide and the program and lays out the folder that `appimagetool` packs, then
/// names it. It has the layout of the other Linux packages, so that the program finds its guide.
pub(crate) fn build(
    repository: &Repository,
    out: &mut impl Write,
) -> Result<Verdict, PackageError> {
    if !cfg!(target_os = "linux") {
        return Err(PackageError::Platform("Linux"));
    }
    if guide::build(repository, out)? == Verdict::Failed {
        return Ok(Verdict::Failed);
    }
    let dependencies = Dependencies::load(repository)?;
    let name = name(dependencies.version(), consts::ARCH)?;
    let installation = linux::installation(repository, &dependencies, &[Program::Window])?;
    let tree = Tree::new(repository.root().join(TREE_FOLDER))?;
    for file in &installation.files {
        tree.write(file)?;
    }
    tree.write(&linux::licence(repository)?)?;
    tree.link(ENTRY_POINT, &linux::program_path(Program::Window))?;
    // `appimagetool` looks for the launcher entry and its icon in the root.
    for path in [linux::launcher_path(), linux::icon_path()] {
        let name = path.rsplit('/').next().unwrap_or(&path);
        tree.link(name, &path)?;
    }
    let name_file = repository.root().join(NAME_FILE);
    fs::write(&name_file, name).map_err(at(&name_file))?;
    writeln!(out, "{}", tree.root().display()).map_err(PackageError::Output)?;
    Ok(Verdict::Passed)
}

/// The name of the file (ADR-0017).
fn name(version: &str, architecture: &str) -> Result<String, PackageError> {
    match architecture {
        "x86_64" | "aarch64" => Ok(format!("Spurwerk-{version}-{architecture}.AppImage\n")),
        _ => Err(PackageError::Platform("x86-64 and arm64")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_has_the_version_and_the_architecture() {
        let name_of = |architecture| name("1.0.0-beta.2", architecture);
        let expected = "Spurwerk-1.0.0-beta.2-aarch64.AppImage\n";
        assert_eq!(name_of("aarch64").unwrap(), expected);
        assert!(name_of("riscv64").is_err());
    }
}
