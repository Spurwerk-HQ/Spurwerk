// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The ad hoc signature of the app for macOS (ADR-0070).

use std::process::Command;

use crate::package::PackageError;
use crate::package::Program;
use crate::package::app_bundle;
use crate::package::read;
use crate::package::run;
use crate::package::tree::FileKind;
use crate::package::tree::InstalledFile;
use crate::package::tree::Tree;

/// The identity that signs without a certificate.
const AD_HOC: &str = "-";
/// The bytes that each hash in the signature of a program covers: a page of memory on Apple Silicon.
/// Without it the version of macOS decides, and two builds differ.
const PAGE_SIZE: &str = "16384";
/// Comes before the name of a program that has no identifier of its own.
const IDENTIFIER_PREFIX: &str = "org.spurwerk.";
/// Where `codesign` writes the hashes of the files in a bundle.
const SEAL: &str = "Contents/_CodeSignature/CodeResources";

/// Lays the `files` of the bundle out in `tree` and signs them; returns them as they are then,
/// with the seal.
pub(super) fn sign(
    tree: &Tree,
    files: Vec<InstalledFile>,
) -> Result<Vec<InstalledFile>, PackageError> {
    for file in &files {
        tree.write(file)?;
    }
    let bundle = tree.root();
    // The signature of the bundle covers that of the program without a window.
    let nested = bundle.join(app_bundle::path(Program::Headless));
    run(
        Command::new("codesign")
            .args(["--force", "--timestamp=none", "--sign", AD_HOC])
            .args(["--pagesize", PAGE_SIZE])
            .args(["--prefix", IDENTIFIER_PREFIX])
            .args([nested.as_path(), bundle]),
        "codesign",
    )?;
    let seal = InstalledFile::new(SEAL.to_owned(), FileKind::Data, Vec::new());
    files
        .into_iter()
        .chain([seal])
        .map(|file| {
            let content = read(&bundle.join(&file.path))?;
            Ok(InstalledFile { content, ..file })
        })
        .collect()
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::env;
    use std::fs;
    use std::io;

    use spwk_testkit::api::TestFolder;

    use super::*;

    fn verify(tree: &Tree) -> io::Result<bool> {
        let status = Command::new("codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(tree.root())
            .status()?;
        Ok(status.success())
    }

    #[test]
    fn the_signature_covers_every_file() {
        let folder = TestFolder::new();
        let root = folder.location(app_bundle::BUNDLE);
        let tree = Tree::new(root.as_path().to_owned()).unwrap();
        let program = fs::read(env::current_exe().unwrap()).unwrap();
        let mut files: Vec<_> = Program::ALL
            .into_iter()
            .map(|one| {
                InstalledFile::new(app_bundle::path(one), FileKind::Program, program.clone())
            })
            .collect();
        let guide = "Contents/Resources/guide.txt";
        let properties = app_bundle::properties("1.0.0").into_bytes();
        for (path, content) in [
            ("Contents/Info.plist", properties),
            (guide, b"text".to_vec()),
        ] {
            files.push(InstalledFile::new(path.to_owned(), FileKind::Data, content));
        }

        let signed = sign(&tree, files).unwrap();
        assert!(verify(&tree).unwrap());
        assert!(signed.iter().all(|file| !file.content.is_empty()));
        assert_eq!(signed.last().unwrap().path, SEAL);

        fs::write(tree.root().join(guide), "other").unwrap();
        assert!(!verify(&tree).unwrap());
    }
}
