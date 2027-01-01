// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The RPM package for Red Hat Enterprise Linux and Rocky Linux (ADR-0014 rule 3, ADR-0037).

use std::fs;
use std::io::Write;

use crate::guide;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::at;
use crate::package::linux;
use crate::package::notices::Dependencies;
use crate::package::shared_library;
use crate::package::tree::FileKind;
use crate::package::tree::InstalledFile;
use crate::package::tree::Tree;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// Holds the source and the spec file for `rpmbuild`; Git ignores it.
const PACKAGE_FOLDER: &str = "out/rpm";
const SPEC_FILE: &str = "spurwerk.spec";
const TEMPLATE: &str = "packaging/linux/spurwerk.spec";
/// Draw the window, open the user guide in the browser and show the dialogs for files.
const RECOMMENDED: [&str; 3] = ["mesa-vulkan-drivers", "xdg-utils", "xdg-desktop-portal"];
/// The licences of what the package holds besides crates: Spurwerk, its icon, the fonts, the
/// standard library of Rust and the `AppStream` file.
const LICENCES: [&str; 5] = [
    "GPL-3.0-or-later",
    "CC-BY-SA-4.0",
    "OFL-1.1",
    "(MIT OR Apache-2.0)",
    "MIT",
];

/// Builds the user guide and both programs, writes the spec file and collects the source that
/// `rpmbuild` unpacks, then names their folder.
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
    let installation = linux::installation(repository, &dependencies, &Program::ALL)?;
    let version = linux::package_version(dependencies.version())?;
    let template = repository.root().join(TEMPLATE);
    let template = fs::read_to_string(&template).map_err(at(&template))?;
    let spec = spec(&template, &version, &dependencies)?;

    // The program package names a checksum of the source package, which holds the permissions of the
    // spec file.
    let folder = Tree::new(repository.root().join(PACKAGE_FOLDER))?;
    folder.write(&InstalledFile::new(
        SPEC_FILE.to_owned(),
        FileKind::Data,
        spec.into_bytes(),
    ))?;
    let tree = Tree::new(folder.root().join(format!("spurwerk-{version}")))?;
    write_files(&tree, &installation.files)?;
    tree.write(&linux::licence(repository)?)?;
    writeln!(out, "{}", folder.root().display()).map_err(PackageError::Output)?;
    Ok(Verdict::Passed)
}

/// The guide links to the installed `%license` files, which also ship without `%doc`.
fn write_files(tree: &Tree, files: &[InstalledFile]) -> Result<(), PackageError> {
    let links = [
        ("OFL.txt", "noto-fonts.txt"),
        ("tabler-icons.txt", "tabler-icons.txt"),
    ]
    .map(|(asset, licence)| (format!("{}/assets/{asset}", linux::GUIDE), licence));
    for file in files {
        if !links.iter().any(|(path, _)| *path == file.path) {
            tree.write(file)?;
        }
    }
    for (path, licence) in links {
        tree.link(&path, &format!("../../../../licenses/spurwerk/{licence}"))?;
    }
    Ok(())
}

/// Fills in what `cargo metadata` and the check of the libraries know.
fn spec(
    template: &str,
    version: &str,
    dependencies: &Dependencies,
) -> Result<String, PackageError> {
    let libraries = shared_library::window_libraries().map(|file| format!("{file}()(64bit)"));
    let recommended = libraries
        .chain(RECOMMENDED.map(str::to_owned))
        .map(|name| format!("Recommends:     {name}"));
    let bundled = dependencies
        .crates()
        .map(|(name, version)| format!("Provides:       bundled(crate({name})) = {version}"));
    Ok(template
        .replace("@VERSION@", version)
        .replace("@LICENCE@", &licence(&dependencies.licences()?))
        .replace("@RECOMMENDED@", &lines(recommended))
        .replace("@BUNDLED@", &lines(bundled)))
}

fn lines(lines: impl Iterator<Item = String>) -> String {
    lines.collect::<Vec<_>>().join("\n")
}

/// Joins the licences of the package and of `crates` into one SPDX expression.
fn licence(crates: &[String]) -> String {
    let mut parts: Vec<String> = LICENCES.map(str::to_owned).into();
    for licence in crates {
        // Older crates separate a choice with a slash, which SPDX no longer knows.
        let licence = licence.replace('/', " OR ");
        let part = if licence.contains(' ') && !licence.starts_with('(') {
            format!("({licence})")
        } else {
            licence
        };
        if !parts.contains(&part) {
            parts.push(part);
        }
    }
    parts.join(" AND ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_licence_joins_every_expression_once() {
        let crates = ["MIT", "MIT/Apache-2.0", "MIT OR Apache-2.0", "Zlib"];
        let expected = "GPL-3.0-or-later AND CC-BY-SA-4.0 AND OFL-1.1 AND (MIT OR Apache-2.0) \
                        AND MIT AND Zlib";
        assert_eq!(licence(&crates.map(str::to_owned)), expected);
    }

    #[test]
    fn the_spec_file_names_what_the_program_holds_and_needs() {
        let repository = Repository::of_this_crate();
        let template = fs::read_to_string(repository.root().join(TEMPLATE)).unwrap();
        let dependencies = Dependencies::load(&repository).unwrap();
        let spec = spec(&template, "1.0.0~beta.2", &dependencies).unwrap();
        for line in [
            "Version:        1.0.0~beta.2",
            "Recommends:     libX11.so.6()(64bit)",
            "Recommends:     xdg-utils",
            "Recommends:     xdg-desktop-portal",
        ] {
            assert!(spec.lines().any(|one| one == line), "{line}");
        }
        assert!(spec.contains("bundled(crate(egui)) = "));
        assert!(!spec.contains("bundled(crate(proptest))"));
        let marker = ["VERSION", "LICENCE", "RECOMMENDED", "BUNDLED"]
            .map(|name| format!("@{name}@"))
            .into_iter()
            .find(|marker| spec.contains(marker));
        assert_eq!(marker, None);
    }
}
