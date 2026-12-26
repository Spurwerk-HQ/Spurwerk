// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What tells the installer of a release from that of a pre-release (ADR-0035 rule 2).

use crate::package::PackageError;
use crate::package::guid;

/// Pre-releases of 1.0.0 count below it, each kind after the one before (O-70).
const PRE_RELEASED: &str = "1.0.0";
const PRE_RELEASE_KINDS: [(&str, u8); 3] = [("alpha", 1), ("beta", 2), ("rc", 3)];

/// One of the two products, which are installed beside each other and never replace each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::package) enum Product {
    Release,
    PreRelease,
}

impl Product {
    pub(in crate::package) fn of(version: &str) -> Self {
        if version.contains('-') {
            Self::PreRelease
        } else {
            Self::Release
        }
    }

    /// The identifier that WiX derives the `UpgradeCode` from; it never changes (ADR-0017 rule 6).
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::Release => "org.spurwerk.spurwerk",
            Self::PreRelease => "org.spurwerk.spurwerk.prerelease",
        }
    }

    /// The name in the Start menu, in Windows' list of apps and of the installation folder.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Release => "Spurwerk",
            Self::PreRelease => "Spurwerk pre-release",
        }
    }

    /// The installer ID of the `PATH` helper and the key below `HKCU\Software` (ADR-0043 rule 1).
    pub(super) const fn installer_id(self) -> &'static str {
        match self {
            Self::Release => "Spurwerk",
            Self::PreRelease => "SpurwerkPrerelease",
        }
    }

    /// The `PATH` helper of the product.
    pub(in crate::package) const fn path_helper(self) -> &'static str {
        match self {
            Self::Release => "spurwerk-path",
            Self::PreRelease => "spurwerk-prerelease-path",
        }
    }
}

/// Identifies one version of a product for one architecture.
pub(super) fn product_code(version: &str, architecture: &str) -> String {
    let id = Product::of(version).id();
    guid::of(format!("{id} {version} {architecture}").as_bytes())
}

/// The version as Windows Installer compares it: three numbers.
///
/// # Errors
///
/// A pre-release of another version than 1.0.0, of an unknown kind or with a number above 65,535
/// has none, nor has a release whose numbers exceed 255, 255 and 65,535.
pub(super) fn product_version(version: &str) -> Result<String, PackageError> {
    let mapped = match version.split_once('-') {
        Some((core, stage)) => pre_release(core, stage),
        None => release(version),
    };
    mapped.ok_or_else(|| PackageError::Version(version.to_owned()))
}

fn release(version: &str) -> Option<String> {
    let mut fields = version.split('.');
    let major: u8 = fields.next()?.parse().ok()?;
    let minor: u8 = fields.next()?.parse().ok()?;
    let patch: u16 = fields.next()?.parse().ok()?;
    let version = format!("{major}.{minor}.{patch}");
    fields.next().is_none().then_some(version)
}

fn pre_release(core: &str, stage: &str) -> Option<String> {
    let (kind, number) = stage.split_once('.')?;
    let kinds = PRE_RELEASE_KINDS.iter();
    let (_, minor) = kinds.copied().find(|(name, _)| *name == kind)?;
    let number: u16 = number.parse().ok()?;
    (core == PRE_RELEASED).then(|| format!("0.{minor}.{number}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(version: &str) -> Vec<u16> {
        let version = product_version(version).unwrap();
        version.split('.').map(|one| one.parse().unwrap()).collect()
    }

    #[test]
    fn every_pre_release_upgrades_the_one_before() {
        let versions = [
            "1.0.0-alpha.1",
            "1.0.0-alpha.2",
            "1.0.0-alpha.10",
            "1.0.0-beta.1",
            "1.0.0-rc.1",
            "1.0.0-rc.2",
            "1.0.0",
            "1.0.1",
            "1.1.0",
        ];
        let numbers: Vec<_> = versions.map(fields).into_iter().collect();
        assert!(numbers.is_sorted_by(|a, b| a < b), "{numbers:?}");
    }

    #[test]
    fn a_version_without_a_number_for_windows_is_refused() {
        for version in [
            "1.0",
            "1.0.0.0",
            "256.0.0",
            "1.0.65536",
            "1.0.0-alpha",
            "1.0.0-alpha.65536",
            "1.0.0-preview.1",
            "1.1.0-alpha.1",
        ] {
            assert!(product_version(version).is_err(), "{version}");
        }
    }

    #[test]
    fn a_pre_release_is_a_product_of_its_own() {
        assert_eq!(Product::of("1.0.0"), Product::Release);
        assert_eq!(Product::of("1.0.0-alpha.1"), Product::PreRelease);
        let (release, other) = (Product::Release, Product::PreRelease);
        assert_ne!(release.id(), other.id());
        assert_ne!(release.name(), other.name());
        assert_ne!(release.installer_id(), other.installer_id());
        assert_ne!(release.path_helper(), other.path_helper());
    }

    #[test]
    fn version_and_architecture_have_a_product_code_of_their_own() {
        let code = product_code("1.0.0", "x86_64");
        assert_eq!(code, product_code("1.0.0", "x86_64"));
        assert_ne!(code, product_code("1.0.0", "aarch64"));
        assert_ne!(code, product_code("1.0.1", "x86_64"));
    }
}
