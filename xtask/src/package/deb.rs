// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The DEB package for Debian and Ubuntu (ADR-0014 rule 3, ADR-0035 rule 4).

use std::env::consts;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::process::Command;

use crate::guide;
use crate::package::PackageError;
use crate::package::at;
use crate::package::linux;
use crate::package::linux::FileKind;
use crate::package::linux::Installation;
use crate::package::linux::InstalledFile;
use crate::package::notices::Dependencies;
use crate::package::shared_library;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// The folder that `dpkg-deb` packs; Git ignores it.
const TREE_FOLDER: &str = "out/deb";
/// The libraries that the recommended packages have to bring, for the checks of the package.
const LIBRARY_LIST: &str = "out/deb-libraries.txt";
const CONTROL_FILE: &str = "DEBIAN/control";
/// The public contact of the project, as in `SECURITY.md`.
const MAINTAINER: &str = "Lucas Greuloch <lucas.greuloch@gmail.com>";
/// Opens the user guide in the browser.
const BROWSER_OPENER: &str = "xdg-utils";
/// Draws the window; every driver for Vulkan provides the second name.
const GRAPHICS_DRIVER: &str = "mesa-vulkan-drivers | vulkan-driver";
const BLOCK: usize = 1024;

const PROGRAM_MODE: u32 = 0o755;
const DATA_MODE: u32 = 0o644;

/// Builds the user guide and both programs and lays out the package as `dpkg-deb` packs it, then
/// names the folder.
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
    let installation = linux::installation(repository, &dependencies)?;
    let control = control(&installation, dependencies.version(), consts::ARCH)?;

    let tree = repository.root().join(TREE_FOLDER);
    match fs::remove_dir_all(&tree) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(at(&tree)(error)),
        _ => {}
    }
    for file in &installation.files {
        write(&tree, file)?;
    }
    let path = CONTROL_FILE.to_owned();
    write(
        &tree,
        &InstalledFile::new(path, FileKind::Data, control.into_bytes()),
    )?;
    let list = repository.root().join(LIBRARY_LIST);
    fs::write(&list, shared_library::window_library_list()).map_err(at(&list))?;
    writeln!(out, "{}", tree.display()).map_err(PackageError::Output)?;
    Ok(Verdict::Passed)
}

/// The file that describes the package, as `deb-control(5)` defines it.
fn control(
    installation: &Installation,
    version: &str,
    architecture: &str,
) -> Result<String, PackageError> {
    let version = debian_version(version)?;
    let architecture = match architecture {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        _ => return Err(PackageError::Platform("x86-64 and arm64")),
    };
    let c_library = installation.c_library;
    let size: usize = installation
        .files
        .iter()
        .map(|file| file.content.len().div_ceil(BLOCK))
        .sum();
    let recommended: Vec<_> = shared_library::debian_window_packages()
        .chain([GRAPHICS_DRIVER, BROWSER_OPENER])
        .collect();
    let recommended = recommended.join(", ");
    Ok(format!(
        "Package: spurwerk
Version: {version}
Architecture: {architecture}
Maintainer: {MAINTAINER}
Installed-Size: {size}
Depends: libc6 (>= {c_library}), libgcc-s1
Recommends: {recommended}
Section: graphics
Priority: optional
Homepage: https://spurwerk.org/
Description: plan, simulate, build and operate a model railway
 Spurwerk covers the whole life of a model railway layout in one application,
 from the track plan to operation.
 .
 The package also holds spurwerk-headless, which runs on a computer without a
 desktop. Such a computer does not need the recommended packages.
"
    ))
}

/// The version for `dpkg`, which sorts `1.0.0~beta.2` before `1.0.0`.
fn debian_version(version: &str) -> Result<String, PackageError> {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b".-".contains(&byte);
    let (release, pre_release) = version.split_once('-').unwrap_or((version, ""));
    if !version.bytes().all(allowed) || pre_release.contains('-') {
        return Err(PackageError::Version(version.to_owned()));
    }
    Ok(if pre_release.is_empty() {
        release.to_owned()
    } else {
        format!("{release}~{pre_release}")
    })
}

/// Writes `file` below `tree` with permissions that do not depend on the user's own settings.
fn write(tree: &Path, file: &InstalledFile) -> Result<(), PackageError> {
    let path = tree.join(&file.path);
    for folder in path
        .ancestors()
        .skip(1)
        .take_while(|one| one.starts_with(tree))
    {
        fs::create_dir_all(folder).map_err(at(folder))?;
        allow(folder, PROGRAM_MODE).map_err(at(folder))?;
    }
    fs::write(&path, &file.content).map_err(at(&path))?;
    let mode = match file.kind {
        FileKind::Program => PROGRAM_MODE,
        FileKind::Data | FileKind::Packed => DATA_MODE,
    };
    allow(&path, mode).map_err(at(&path))?;
    if file.kind == FileKind::Packed {
        let program = "gzip";
        let status = Command::new(program)
            .args(["--best", "--no-name"])
            .arg(&path)
            .status()
            .map_err(|source| PackageError::Start { program, source })?;
        if !status.success() {
            return Err(PackageError::Failed(program));
        }
    }
    Ok(())
}

#[cfg(unix)]
fn allow(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;

    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn allow(_path: &Path, _mode: u32) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use crate::package::shared_library::Version;

    use super::*;

    fn installation() -> Installation {
        let file =
            |name: &str, size| InstalledFile::new(name.to_owned(), FileKind::Data, vec![0; size]);
        Installation {
            files: vec![file("usr/bin/a", BLOCK + 1), file("usr/share/b", 1)],
            c_library: Version::OLDEST,
        }
    }

    #[test]
    fn a_pre_release_comes_before_its_release() {
        let version = |text| debian_version(text).unwrap();
        assert_eq!(version("1.0.0"), "1.0.0");
        assert_eq!(version("1.0.0-beta.2"), "1.0.0~beta.2");
        for wrong in ["1.0.0-a-b", "1.0.0+build", "1.0 0"] {
            assert!(debian_version(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn the_description_names_what_the_package_needs() {
        let control = control(&installation(), "1.0.0-rc.1", "aarch64").unwrap();
        for line in [
            "Version: 1.0.0~rc.1",
            "Architecture: arm64",
            "Installed-Size: 3",
            "Depends: libc6 (>= 0.0), libgcc-s1",
        ] {
            assert!(control.lines().any(|one| one == line), "{line}");
        }
        let recommended = control
            .lines()
            .find(|line| line.starts_with("Recommends: "));
        let recommended = recommended.unwrap();
        for package in ["libwayland-client0", "xdg-utils", "vulkan-driver"] {
            assert!(recommended.contains(package), "{package}");
        }
    }

    #[test]
    fn other_architectures_have_no_package() {
        assert!(control(&installation(), "1.0.0", "riscv64").is_err());
    }
}
