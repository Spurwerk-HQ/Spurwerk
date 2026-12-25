// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the name of a package says about it.

use serde::Deserialize;

use crate::package::Program;
use crate::package::msi::Product;

/// The formats that Spurwerk is packed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum PackageKind {
    AppImage,
    Deb,
    Flatpak,
    #[serde(rename = "macos-app")]
    MacOsApp,
    Msi,
    Portable,
    Rpm,
}

/// The processors that Spurwerk runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub(super) enum Architecture {
    #[serde(rename = "x86_64")]
    X86,
    #[serde(rename = "aarch64")]
    Arm,
}

/// A program that Cargo builds for a package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PackedProgram {
    Spurwerk(Program),
    /// The `PATH` helper of the installer for Windows.
    PathHelper(Product),
}

/// A package by its file name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PackageFile {
    name: String,
    kind: PackageKind,
    architecture: Architecture,
}

impl PackageKind {
    /// The end of the file name, with what stands between it and the architecture.
    const ENDINGS: [(&str, Self); 7] = [
        ("-portable.zip", Self::Portable),
        (".AppImage", Self::AppImage),
        (".deb", Self::Deb),
        (".flatpak", Self::Flatpak),
        (".msi", Self::Msi),
        (".rpm", Self::Rpm),
        (".zip", Self::MacOsApp),
    ];

    /// The programs of the packages of `version`.
    pub(super) fn programs(self, version: &str) -> Vec<PackedProgram> {
        let both = Program::ALL.map(PackedProgram::Spurwerk);
        match self {
            Self::AppImage => vec![PackedProgram::Spurwerk(Program::Window)],
            Self::Deb | Self::Flatpak | Self::MacOsApp | Self::Portable | Self::Rpm => {
                both.to_vec()
            }
            Self::Msi => {
                let helper = PackedProgram::PathHelper(Product::of(version));
                both.into_iter().chain([helper]).collect()
            }
        }
    }
}

impl Architecture {
    /// The names in the file names; Debian has its own.
    const NAMES: [(&str, Self); 4] = [
        ("x86_64", Self::X86),
        ("amd64", Self::X86),
        ("aarch64", Self::Arm),
        ("arm64", Self::Arm),
    ];
}

impl PackedProgram {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Spurwerk(program) => program.name(),
            Self::PathHelper(product) => product.path_helper(),
        }
    }
}

impl PackageFile {
    pub(super) fn parse(name: &str) -> Option<Self> {
        if !name.to_ascii_lowercase().starts_with("spurwerk") {
            return None;
        }
        let mut endings = PackageKind::ENDINGS.into_iter();
        let (start, kind) =
            endings.find_map(|(ending, kind)| Some((name.strip_suffix(ending)?, kind)))?;
        let mut names = Architecture::NAMES.into_iter();
        let (_, architecture) = names.find(|(name, _)| start.ends_with(name))?;
        Some(Self {
            name: name.to_owned(),
            kind,
            architecture,
        })
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) const fn kind(&self) -> PackageKind {
        self.kind
    }

    pub(super) const fn architecture(&self) -> Architecture {
        self.architecture
    }

    /// The target that Cargo builds the programs for.
    pub(super) const fn target(&self) -> &'static str {
        match (self.kind, self.architecture) {
            (PackageKind::Msi | PackageKind::Portable, Architecture::X86) => {
                "x86_64-pc-windows-msvc"
            }
            (PackageKind::Msi | PackageKind::Portable, Architecture::Arm) => {
                "aarch64-pc-windows-msvc"
            }
            (PackageKind::MacOsApp, Architecture::X86) => "x86_64-apple-darwin",
            (PackageKind::MacOsApp, Architecture::Arm) => "aarch64-apple-darwin",
            (
                PackageKind::AppImage | PackageKind::Deb | PackageKind::Flatpak | PackageKind::Rpm,
                Architecture::X86,
            ) => "x86_64-unknown-linux-gnu",
            (
                PackageKind::AppImage | PackageKind::Deb | PackageKind::Flatpak | PackageKind::Rpm,
                Architecture::Arm,
            ) => "aarch64-unknown-linux-gnu",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_tells_the_format_and_the_target() {
        for (name, kind, target) in [
            (
                "Spurwerk-1.0.0-alpha.1-x86_64.msi",
                PackageKind::Msi,
                "x86_64-pc-windows-msvc",
            ),
            (
                "Spurwerk-1.0.0-aarch64-portable.zip",
                PackageKind::Portable,
                "aarch64-pc-windows-msvc",
            ),
            (
                "Spurwerk-1.0.0-x86_64.AppImage",
                PackageKind::AppImage,
                "x86_64-unknown-linux-gnu",
            ),
            (
                "Spurwerk-1.0.0-aarch64.flatpak",
                PackageKind::Flatpak,
                "aarch64-unknown-linux-gnu",
            ),
            (
                "spurwerk_1.0.0~alpha.1_arm64.deb",
                PackageKind::Deb,
                "aarch64-unknown-linux-gnu",
            ),
            (
                "spurwerk-1.0.0-1.el10.aarch64.rpm",
                PackageKind::Rpm,
                "aarch64-unknown-linux-gnu",
            ),
            (
                "Spurwerk-1.0.0-aarch64.zip",
                PackageKind::MacOsApp,
                "aarch64-apple-darwin",
            ),
        ] {
            let package = PackageFile::parse(name).unwrap();
            assert_eq!((package.kind(), package.target()), (kind, target), "{name}");
        }
        for name in ["Spurwerk-1.0.0.msi", "other-x86_64.msi", "SHA256SUMS.txt"] {
            assert_eq!(PackageFile::parse(name), None, "{name}");
        }
    }

    #[test]
    fn only_the_installer_brings_the_helper_of_its_product() {
        let names = |kind: PackageKind, version| {
            let programs = kind.programs(version).into_iter();
            programs.map(PackedProgram::name).collect::<Vec<_>>()
        };
        assert_eq!(names(PackageKind::AppImage, "1.0.0"), ["spurwerk"]);
        assert_eq!(
            names(PackageKind::Deb, "1.0.0"),
            ["spurwerk", "spurwerk-headless"]
        );
        assert_eq!(
            names(PackageKind::Msi, "1.0.0-rc.1"),
            ["spurwerk", "spurwerk-headless", "spurwerk-prerelease-path"]
        );
    }
}
