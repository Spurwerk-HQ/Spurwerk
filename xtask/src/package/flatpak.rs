// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the Flatpak holds (ADR-0014 rule 3, ADR-0035 rule 4).

mod bundle;

use std::env::consts;
use std::fs;
use std::io::Write;
use std::path::Path;

use crate::guide;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::at;
use crate::package::linux;
use crate::package::notices::Dependencies;
use crate::package::read;
use crate::package::source_time;
use crate::package::tree::FileKind;
use crate::package::tree::InstalledFile;
use crate::package::tree::Tree;
use crate::repository::Repository;
use crate::verdict::Verdict;

pub(crate) use crate::package::flatpak::bundle::BundleError;

/// The folder that `flatpak-builder` starts from; Git ignores it.
const FOLDER: &str = "out/flatpak";
const MANIFEST: &str = "org.spurwerk.spurwerk.json";
/// The folder that the manifest copies to `/app`.
const CONTENT: &str = "files";
/// The folder of other Linux packages that `/app` stands for.
const PREFIX: &str = "usr/";

/// Builds the user guide and both programs and lays out the folder that `flatpak-builder` starts
/// from, with the name of the bundle and its branch in a file each.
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
    let version = dependencies.version();
    let installation = linux::installation(repository, &dependencies, &Program::ALL)?;
    let folder = Tree::new(repository.root().join(FOLDER))?;
    for file in installation.files {
        folder.write(&InstalledFile {
            path: path_in_folder(&file.path),
            ..file
        })?;
    }
    let licence = linux::licence(repository)?;
    folder.write(&InstalledFile {
        path: path_in_folder(&licence.path),
        ..licence
    })?;
    let manifest = repository.root().join(linux::SOURCE).join(MANIFEST);
    let name = linux::file_name(version, consts::ARCH, "flatpak")?;
    for (path, content) in [
        (MANIFEST, read(&manifest)?),
        ("name", name.into_bytes()),
        ("branch", branch(version).into()),
    ] {
        let file = InstalledFile::new(path.to_owned(), FileKind::Data, content);
        folder.write(&file)?;
    }
    writeln!(out, "{}", folder.root().display()).map_err(PackageError::Output)?;
    Ok(Verdict::Passed)
}

/// Replaces the time at which `flatpak build-bundle` wrote the bundle `file` with that of the
/// source, so that two builds give the same bytes (R-SEC-12).
pub(crate) fn seal(repository: &Repository, file: &Path) -> Result<Verdict, PackageError> {
    let mut bytes = read(file)?;
    bundle::set_time(&mut bytes, source_time(repository)?)?;
    fs::write(file, bytes).map_err(at(file))?;
    Ok(Verdict::Passed)
}

fn path_in_folder(path: &str) -> String {
    format!("{CONTENT}/{}", path.strip_prefix(PREFIX).unwrap_or(path))
}

/// Pre-releases have a branch of their own, so that they install beside a release.
fn branch(version: &str) -> &'static str {
    if version.contains('-') {
        "beta"
    } else {
        "stable"
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    #[test]
    fn a_pre_release_installs_beside_a_release() {
        assert_eq!(branch("1.0.0"), "stable");
        assert_eq!(branch("1.0.0-beta.2"), "beta");
    }

    #[test]
    fn the_programs_find_their_guide() {
        let program = path_in_folder(&linux::program_path(Program::Window));
        assert_eq!(program, "files/bin/spurwerk");
        let guide = path_in_folder("usr/share/doc/spurwerk/guide/en-GB/index.html");
        assert_eq!(guide, "files/share/doc/spurwerk/guide/en-GB/index.html");
    }

    #[test]
    fn the_sandbox_allows_only_what_was_decided() {
        let repository = Repository::of_this_crate();
        let path = format!("{}/{MANIFEST}", linux::SOURCE);
        let manifest: Value = serde_json::from_str(&repository.read(&path).unwrap()).unwrap();
        assert_eq!(manifest["id"], linux::APP_ID);
        assert_eq!(manifest["runtime-version"], "26.08");
        let allowed = [
            "--socket=wayland",
            "--socket=x11",
            "--device=dri",
            "--device=all",
            "--share=network",
            "--talk-name=org.a11y.Bus",
        ];
        assert_eq!(manifest["finish-args"], Value::from(allowed.to_vec()));
    }
}
