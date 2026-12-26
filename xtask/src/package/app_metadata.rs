// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The `AppStream` file, from which software centres describe the app (ADR-0037 rule 4, ADR-0065).

use std::time::Duration;
use std::time::SystemTime;

use crate::date::Date;
use crate::package::PackageError;
use crate::package::linux;
use crate::package::source_time;
use crate::package::tree::FileKind;
use crate::package::tree::InstalledFile;
use crate::repository::Repository;

/// The `AppStream` file of the packages of `version`.
pub(super) fn file(repository: &Repository, version: &str) -> Result<InstalledFile, PackageError> {
    let name = format!("{}.metainfo.xml", linux::APP_ID);
    let template = repository.read(&format!("{}/{name}", linux::SOURCE))?;
    let source_time = SystemTime::UNIX_EPOCH + Duration::from_secs(source_time(repository)?);
    let content = fill(&template, version, Date::of(source_time))?;
    let path = format!("usr/share/metainfo/{name}");
    Ok(InstalledFile::new(
        path,
        FileKind::Data,
        content.into_bytes(),
    ))
}

/// Names the release that the package holds.
fn fill(template: &str, version: &str, date: Date) -> Result<String, PackageError> {
    let kind = if version.contains('-') {
        "development"
    } else {
        "stable"
    };
    Ok(template
        .replace("@VERSION@", &linux::package_version(version)?)
        .replace("@DATE@", &date.to_string())
        .replace("@TYPE@", kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_names_the_release_that_the_package_holds() {
        let template = Repository::of_this_crate()
            .read("packaging/linux/org.spurwerk.spurwerk.metainfo.xml")
            .unwrap();
        let day = Date::of(SystemTime::UNIX_EPOCH);
        for (version, release) in [
            (
                "1.0.0-beta.2",
                r#"<release version="1.0.0~beta.2" date="1970-01-01" type="development"/>"#,
            ),
            (
                "1.0.0",
                r#"<release version="1.0.0" date="1970-01-01" type="stable"/>"#,
            ),
        ] {
            let filled = fill(&template, version, day).unwrap();
            assert!(filled.contains(release), "{filled}");
            assert!(!filled.contains('@'), "{filled}");
        }
    }
}
