// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the releases publish on the site, put together (ADR-0016 rules 3 and 4).

use std::collections::BTreeMap;

use crate::release_version::ReleaseVersion;

/// Files by their path on the site, with `/` between folders.
pub(crate) type SiteFiles = BTreeMap<String, Vec<u8>>;

pub(super) const SCHEMAS: &str = "schemas/";
const SPECIFICATIONS: &str = "spec/";
/// The parts of the path of a file that belongs to one version of a specification.
const VERSIONED_DEPTH: usize = 4;

/// Two releases publish different schemas under one address.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("{version} publishes another schema at {path} than an earlier release")]
pub(crate) struct ChangedSchema {
    path: String,
    version: ReleaseVersion,
}

/// Puts the files of all releases together.
///
/// What a release has published under a version stays as it is. A pre-release shares no data with
/// another version, so a later one replaces its files. The pages above the versions are those of the
/// latest version.
pub(super) fn merge(
    mut parts: Vec<(ReleaseVersion, SiteFiles)>,
) -> Result<SiteFiles, ChangedSchema> {
    parts.sort_by_key(|(version, _)| *version);
    let mut merged: BTreeMap<String, (bool, Vec<u8>)> = BTreeMap::new();
    for (version, files) in parts {
        for (path, content) in files {
            if let Some((is_fixed, earlier)) = merged.get(&path)
                && *is_fixed
            {
                if path.starts_with(SCHEMAS) && *earlier != content {
                    return Err(ChangedSchema { path, version });
                }
                continue;
            }
            let is_fixed = !version.is_pre_release() && is_versioned(&path);
            merged.insert(path, (is_fixed, content));
        }
    }
    let files = merged.into_iter();
    Ok(files.map(|(path, (_, content))| (path, content)).collect())
}

/// Whether the address of the file names a version.
fn is_versioned(path: &str) -> bool {
    !path.starts_with(SPECIFICATIONS) || path.split('/').count() >= VERSIONED_DEPTH
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(version: &str, files: &[(&str, &str)]) -> (ReleaseVersion, SiteFiles) {
        let files = files.iter();
        let files = files.map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()));
        (ReleaseVersion::parse(version).unwrap(), files.collect())
    }

    fn text<'a>(files: &'a SiteFiles, path: &str) -> &'a str {
        str::from_utf8(&files[path]).unwrap()
    }

    #[test]
    fn a_published_version_is_never_changed() {
        let page = "spec/project/1/index.html";
        let schema = "schemas/project/track-1.json";
        let first = part(
            "1.0.0",
            &[(page, "first"), (schema, "{}"), ("spec/index.html", "a")],
        );
        let later = [(page, "later"), (schema, "{}"), ("spec/index.html", "b")];
        let merged = merge(vec![part("1.1.0", &later), first]).unwrap();
        assert_eq!(text(&merged, page), "first");
        assert_eq!(text(&merged, "spec/index.html"), "b");
    }

    #[test]
    fn a_changed_schema_is_refused() {
        let schema = "schemas/project/track-1.json";
        let parts = vec![
            part("1.0.0", &[(schema, "{}")]),
            part("1.1.0", &[(schema, "[]")]),
        ];
        let expected = ChangedSchema {
            path: schema.to_owned(),
            version: ReleaseVersion::parse("1.1.0").unwrap(),
        };
        assert_eq!(merge(parts), Err(expected));
    }

    #[test]
    fn a_later_version_replaces_what_a_pre_release_published() {
        let schema = "schemas/project/track-1.json";
        let guide = "guide/1.0.0-alpha.1/de/index.html";
        let merged = merge(vec![
            part("1.0.0-alpha.1", &[(schema, "1"), (guide, "guide")]),
            part("1.0.0-alpha.2", &[(schema, "2")]),
        ]);
        let merged = merged.unwrap();
        assert_eq!(text(&merged, schema), "2");
        assert_eq!(text(&merged, guide), "guide");
    }
}
