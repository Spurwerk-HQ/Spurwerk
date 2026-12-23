// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The format guard: a version of a specification that a release holds stays as it is (ADR-0016
//! rule 3).

use crate::repository::Repository;
use crate::repository::RepositoryError;

/// Where the specifications are, each in a folder of its own.
const SPECIFICATIONS: &str = "docs/spec/*/**";

/// What differs from the specifications of the releases.
pub(super) fn check(repository: &Repository) -> Result<Vec<String>, RepositoryError> {
    let mut problems = Vec::new();
    let tags = repository.git(&["tag", "--list", "v*"])?;
    for tag in tags.lines().filter(|tag| is_release(tag)) {
        let pathspec = format!(":(glob){SPECIFICATIONS}");
        let changed = repository.git(&[
            "diff",
            "--name-only",
            "--no-renames",
            "--diff-filter=a",
            tag,
            "--",
            &pathspec,
        ])?;
        let changed = changed.lines();
        problems.extend(changed.map(|file| {
            format!("{file} differs from the one in {tag}; a change needs a new version of it")
        }));
    }
    Ok(problems)
}

/// Whether `tag` names a release and no pre-release, from 1.0.0 on.
fn is_release(tag: &str) -> bool {
    let Some(version) = tag.strip_prefix('v') else {
        return false;
    };
    let numbers: Vec<_> = version.split('.').map(str::parse::<u32>).collect();
    matches!(numbers.as_slice(), [Ok(1..), Ok(_), Ok(_)])
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use spwk_testkit::api::TestFolder;

    use super::*;

    #[test]
    fn only_releases_from_1_0_0_on_freeze_a_version() {
        for (tag, is_frozen) in [
            ("v1.0.0", true),
            ("v2.13.4", true),
            ("v0.9.0", false),
            ("v1.0.0-rc.1", false),
            ("v1", false),
            ("1.0.0", false),
        ] {
            assert_eq!(is_release(tag), is_frozen, "{tag}");
        }
    }

    /// A commit that needs nothing of the user's configuration.
    const COMMIT: [&str; 9] = [
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.org",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "--quiet",
        "--message=x",
    ];

    fn write(root: &Path, file: &str, text: &str) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn a_change_of_a_released_version_is_found() {
        let folder = TestFolder::new();
        let root = folder.path();
        let repository = Repository::at(root);
        repository.git(&["init", "--quiet"]).unwrap();
        write(root, "docs/spec/README.md", "index");
        write(root, "docs/spec/project/track-1.json", "{}");
        repository.git(&["add", "."]).unwrap();
        repository.git(&COMMIT).unwrap();
        repository
            .git(&["tag", "--no-sign", "v1.0.0-rc.1"])
            .unwrap();
        write(root, "docs/spec/project/track-1.json", "[]");
        assert_eq!(check(&repository).unwrap(), Vec::<String>::new());

        repository.git(&["tag", "--no-sign", "v1.0.0"]).unwrap();
        write(root, "docs/spec/README.md", "new index");
        write(root, "docs/spec/project/track-2.json", "{}");
        let problems = check(&repository).unwrap();
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("docs/spec/project/track-1.json"));
    }
}
