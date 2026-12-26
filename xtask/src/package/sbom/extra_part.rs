// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts that Cargo does not know (`packaging/components.json`).

use std::path::PathBuf;

use serde::Deserialize;

use crate::package::PackageError;
use crate::package::sbom::SbomError;
use crate::package::sbom::bill::Component;
use crate::package::sbom::package_file::Architecture;
use crate::package::sbom::package_file::PackageFile;
use crate::package::sbom::package_file::PackageKind;
use crate::repository::Repository;

const LIST: &str = "packaging/components.json";

/// A part with the packages that hold it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExtraPart {
    packages: Vec<PackageKind>,
    /// Absent for a part that is the same for every architecture.
    architecture: Option<Architecture>,
    component: Component,
}

impl ExtraPart {
    pub(super) fn belongs_to(&self, package: &PackageFile) -> bool {
        let is_built_for = |wanted| wanted == package.architecture();
        self.packages.contains(&package.kind()) && self.architecture.is_none_or(is_built_for)
    }

    pub(super) const fn component(&self) -> &Component {
        &self.component
    }
}

/// Reads the list.
pub(super) fn load(repository: &Repository) -> Result<Vec<ExtraPart>, PackageError> {
    let parts = serde_json::from_str(&repository.read(LIST)?);
    Ok(parts.map_err(|source| SbomError::Read {
        path: PathBuf::from(LIST),
        source,
    })?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORKFLOW: &str = ".github/workflows/release.yml";

    fn parts_of(name: &str) -> Vec<String> {
        let package = PackageFile::parse(name).unwrap();
        let parts = load(&Repository::of_this_crate()).unwrap().into_iter();
        let parts = parts.filter(|part| part.belongs_to(&package));
        parts
            .map(|part| part.component().reference().to_owned())
            .collect()
    }

    #[test]
    fn every_package_names_what_it_holds() {
        let always = ["rust-standard-library", "noto-sans", "noto-sans-mono"];
        assert_eq!(parts_of("Spurwerk-1.0.0-x86_64-portable.zip"), always);
        assert_eq!(parts_of("Spurwerk-1.0.0-aarch64.zip"), always);
        let installer = parts_of("Spurwerk-1.0.0-x86_64.msi");
        assert_eq!(installer[3..], ["msi-path-guard-wix", "wix-dialogs"]);
        for architecture in ["x86_64", "aarch64"] {
            let image = parts_of(&format!("Spurwerk-1.0.0-{architecture}.AppImage"));
            let runtimes = image.iter().filter(|part| *part == "appimage-runtime");
            assert_eq!(runtimes.count(), 1);
        }
    }

    #[test]
    fn the_versions_are_those_that_the_packages_are_built_with() {
        let repository = Repository::of_this_crate();
        let toolchain = repository.read("rust-toolchain.toml").unwrap();
        let workflow = repository.read(WORKFLOW).unwrap();
        for part in load(&repository).unwrap() {
            let component = part.component();
            let version = component.text("version").unwrap();
            match component.reference() {
                "rust-standard-library" => {
                    assert!(toolchain.contains(&format!("channel = \"{version}\"")));
                }
                "msi-path-guard-wix" => {
                    assert!(workflow.contains(&format!("PATH_GUARD_VERSION: {version}\n")));
                }
                "wix-dialogs" => assert!(workflow.contains(&format!("WIX_VERSION: {version}\n"))),
                "appimage-runtime" => {
                    let checksum = component.first_hash().unwrap();
                    assert!(workflow.contains(&format!("runtime_sha256: {checksum}\n")));
                }
                _ => {}
            }
        }
    }
}
