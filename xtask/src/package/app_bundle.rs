// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The app bundle for macOS (ADR-0035 rule 3, ADR-0017 rule 2).

use crate::folder;
use crate::guide;
use crate::package::FONT_LICENCE;
use crate::package::LICENCE;
use crate::package::MINIMUM_MACOS;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::TABLER_LICENCE;
use crate::package::notices;
use crate::package::notices::Dependencies;
use crate::package::read;
use crate::package::tree::FileKind;
use crate::package::tree::InstalledFile;
use crate::repository::Repository;

/// The bundle, which macOS shows without its ending.
pub(super) const BUNDLE: &str = "Spurwerk.app";
/// The file with the icon in the resources of the bundle.
const ICON: &str = "Spurwerk.icns";
const IDENTIFIER: &str = "org.spurwerk.spurwerk";
const PROPERTIES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key>
	<string>en-GB</string>
	<key>CFBundleExecutable</key>
	<string>{program}</string>
	<key>CFBundleIconFile</key>
	<string>{icon}</string>
	<key>CFBundleIdentifier</key>
	<string>{identifier}</string>
	<key>CFBundleInfoDictionaryVersion</key>
	<string>6.0</string>
	<key>CFBundleLocalizations</key>
	<array>
		<string>en-GB</string>
		<string>de-DE</string>
	</array>
	<key>CFBundleName</key>
	<string>Spurwerk</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>{version}</string>
	<key>CFBundleVersion</key>
	<string>{version}</string>
	<key>LSMinimumSystemVersion</key>
	<string>{minimum}</string>
	<key>NSHighResolutionCapable</key>
	<true/>
</dict>
</plist>
"#;

/// Builds both programs and collects them with the guide, which has to be built already, and the
/// `icon` in the format of macOS. The paths start in the bundle.
pub(super) fn files(
    repository: &Repository,
    dependencies: &Dependencies,
    icon: Vec<u8>,
) -> Result<Vec<InstalledFile>, PackageError> {
    let mut files = Vec::new();
    for program in Program::ALL {
        let content = program.build(repository, dependencies)?;
        files.push(InstalledFile::new(
            path(program),
            FileKind::Program,
            content,
        ));
    }
    for (name, source) in folder::files(&repository.root().join(guide::GUIDE_FOLDER))? {
        files.push(resource(&format!("guide/{name}"), read(&source)?));
    }
    for (source, name) in [
        (LICENCE, "LICENSE.md"),
        (FONT_LICENCE, "licences/noto-fonts.txt"),
        (TABLER_LICENCE, "licences/tabler-icons.txt"),
    ] {
        files.push(resource(name, read(&repository.root().join(source))?));
    }
    files.push(resource(
        "licences/crates.txt",
        dependencies.notices(&[])?.into_bytes(),
    ));
    files.push(resource(
        "licences/rust-standard-library.html",
        notices::of_rust(repository)?,
    ));
    files.push(resource(ICON, icon));
    let properties = properties(dependencies.version()).into_bytes();
    files.push(file("Info.plist", FileKind::Data, properties));
    Ok(files)
}

/// The path of `program` in the bundle.
pub(super) fn path(program: Program) -> String {
    format!("Contents/MacOS/{program}")
}

fn file(path: &str, kind: FileKind, content: Vec<u8>) -> InstalledFile {
    InstalledFile::new(format!("Contents/{path}"), kind, content)
}

fn resource(path: &str, content: Vec<u8>) -> InstalledFile {
    file(&format!("Resources/{path}"), FileKind::Data, content)
}

/// What macOS has to know about the app.
pub(super) fn properties(version: &str) -> String {
    PROPERTIES
        .replace("{program}", Program::Window.name())
        .replace("{icon}", ICON)
        .replace("{identifier}", IDENTIFIER)
        .replace("{version}", numbers(version))
        .replace("{minimum}", MINIMUM_MACOS)
}

/// The three numbers of `version`; macOS knows no form for a pre-release.
fn numbers(version: &str) -> &str {
    version
        .split_once('-')
        .map_or(version, |(numbers, _)| numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_properties_name_the_app_and_its_version() {
        let properties = properties("1.0.0-beta.2");
        for value in [IDENTIFIER, "1.0.0", "spurwerk", ICON, MINIMUM_MACOS] {
            let value = format!("<string>{value}</string>");
            assert!(properties.contains(&value), "{value}");
        }
        assert!(!properties.contains(['{', '}']), "{properties}");
    }
}
