// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask changelog`: folds the fragments into the section of a release
//! (`changelog.d/README.md`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::io::Write;
use std::time::SystemTime;

use crate::changelog_fragment;
use crate::changelog_fragment::Fragment;
use crate::changelog_fragment::FragmentError;
use crate::changelog_fragment::FragmentName;
use crate::changelog_fragment::Section;
use crate::date::Date;
use crate::repository::Repository;
use crate::repository::RepositoryError;
use crate::verdict::Verdict;

pub(crate) const CHANGELOG: &str = "CHANGELOG.md";
const UNRELEASED: &str = "## [Unreleased]\n";
const REPOSITORY: &str = "https://github.com/Spurwerk-HQ/Spurwerk";
/// The kinds of pre-releases (O-70).
const PRE_RELEASES: [&str; 3] = ["alpha", "beta", "rc"];
/// The longest line of an item with its link to the issue.
const LINE_WIDTH: usize = 100;

/// Why the fragments cannot be folded; nothing has changed then.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ChangelogError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error("`{0}` is not a version such as 1.0.0-alpha.1, without the `v` of the tag")]
    Version(String),
    #[error("{file}: {error}")]
    Fragment { file: String, error: FragmentError },
    #[error("there is no fragment to fold")]
    NoFragment,
    #[error("{CHANGELOG} has no section `## [Unreleased]`")]
    NoUnreleased,
    #[error("{CHANGELOG} has text under `## [Unreleased]`, which belongs in a fragment")]
    UnreleasedText,
    #[error("{CHANGELOG} has a section for {0} already")]
    Released(String),
    #[error("a file could not be changed: {0}")]
    Write(#[from] io::Error),
}

/// Folds every fragment into the section of `version` and deletes them.
pub(crate) fn run(
    repository: &Repository,
    version: &str,
    out: &mut impl Write,
) -> Result<Verdict, ChangelogError> {
    let mut fragments = Vec::new();
    let files = changelog_fragment::files(repository)?;
    for file in &files {
        let parsed = Fragment::parse(file.name(), &repository.read(file.path())?);
        fragments.push(parsed.map_err(|error| ChangelogError::Fragment {
            file: file.path().to_owned(),
            error,
        })?);
    }
    let changelog = repository.read(CHANGELOG)?.replace("\r\n", "\n");
    let today = Date::of(SystemTime::now());
    let changelog = fold(&changelog, fragments, version, today)?;
    fs::write(repository.root().join(CHANGELOG), changelog)?;
    for file in &files {
        fs::remove_file(repository.root().join(file.path()))?;
    }
    writeln!(out, "folded {} fragments into {version}", files.len())?;
    Ok(Verdict::Passed)
}

/// The text of the changelog with a section for `version`.
fn fold(
    changelog: &str,
    mut fragments: Vec<Fragment>,
    version: &str,
    today: Date,
) -> Result<String, ChangelogError> {
    if !is_version(version) {
        return Err(ChangelogError::Version(version.to_owned()));
    }
    if fragments.is_empty() {
        return Err(ChangelogError::NoFragment);
    }
    let (head, rest) = changelog
        .split_once(UNRELEASED)
        .ok_or(ChangelogError::NoUnreleased)?;
    let (sections, links) = split_links(rest);
    let previous = sections.lines().find_map(released_version);
    if sections
        .lines()
        .filter_map(released_version)
        .any(|old| old == version)
    {
        return Err(ChangelogError::Released(version.to_owned()));
    }
    let start = sections.find("## [").unwrap_or(sections.len());
    let (unreleased, released) = sections.split_at(start);
    if !unreleased.trim().is_empty() {
        return Err(ChangelogError::UnreleasedText);
    }

    fragments.sort_by(|one, other| one.name.cmp(&other.name));
    let mut text = format!("{head}{UNRELEASED}\n## [{version}] - {today}\n");
    push_sections(&mut text, &fragments);
    let released = released.trim_end();
    if !released.is_empty() {
        text.extend(["\n", released, "\n"]);
    }
    let target = previous.map_or_else(
        || format!("releases/tag/v{version}"),
        |previous| format!("compare/v{previous}...v{version}"),
    );
    let _infallible = write!(
        text,
        "\n[Unreleased]: {REPOSITORY}/compare/v{version}...HEAD\n[{version}]: {REPOSITORY}/{target}\n"
    );
    for link in links
        .lines()
        .filter(|link| !link.starts_with("[Unreleased]:"))
    {
        text.extend([link, "\n"]);
    }
    Ok(text)
}

/// What the changelog says about `version`, without the heading.
pub(crate) fn section<'a>(changelog: &'a str, version: &str) -> Option<&'a str> {
    let mut start = None;
    let mut position = 0;
    for line in changelog.split_inclusive('\n') {
        let released = released_version(line);
        if start.is_some() && released.is_some() {
            break;
        }
        position += line.len();
        if released == Some(version) {
            start = Some(position);
        }
    }
    let (section, _links) = split_links(changelog.get(start?..position)?);
    Some(section)
}

/// The items of `fragments`, which are sorted, under the headings of their sections.
fn push_sections(text: &mut String, fragments: &[Fragment]) {
    let mut sections: BTreeMap<Section, Vec<String>> = BTreeMap::new();
    for fragment in fragments {
        let items = fragment
            .items
            .iter()
            .map(|item| linked(item, &fragment.name));
        sections.entry(fragment.section).or_default().extend(items);
    }
    for (section, items) in sections {
        text.extend(["\n### ", section.title(), "\n\n"]);
        for item in items {
            text.extend(["- ", &item, "\n"]);
        }
    }
}

/// The item with a link to its issue, on a line of its own where it does not fit.
fn linked(item: &str, name: &FragmentName) -> String {
    let FragmentName::Issue { number, .. } = name else {
        return item.to_owned();
    };
    let link = format!("([#{number}]({REPOSITORY}/issues/{number}))");
    let last_line = item.lines().next_back().unwrap_or(item);
    let width = last_line.chars().count() + 1 + link.len();
    let separator = if width > LINE_WIDTH { "\n  " } else { " " };
    format!("{item}{separator}{link}")
}

/// Splits the link references off the end of `text`.
fn split_links(text: &str) -> (&str, &str) {
    let is_link = |line: &str| line.starts_with('[') && line.contains("]: ");
    let links = text
        .split_inclusive('\n')
        .rev()
        .take_while(|line| is_link(line) || line.trim().is_empty());
    let length: usize = links.map(str::len).sum();
    let (sections, links) = text.split_at(text.len() - length);
    (sections, links.trim_start())
}

/// The version of the heading `line`, if it is the one of a release.
fn released_version(line: &str) -> Option<&str> {
    let (version, _date) = line.strip_prefix("## [")?.split_once("] - ")?;
    Some(version)
}

/// Whether `version` follows the scheme of O-70.
fn is_version(version: &str) -> bool {
    let is_number = |text: &str| {
        let is_plain = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
        is_plain && (text == "0" || !text.starts_with('0'))
    };
    let (core, pre_release) = match version.split_once('-') {
        Some((core, pre_release)) => (core, Some(pre_release)),
        None => (version, None),
    };
    let is_core = core.split('.').count() == 3 && core.split('.').all(is_number);
    is_core
        && pre_release.is_none_or(|text| {
            text.split_once('.')
                .is_some_and(|(kind, number)| PRE_RELEASES.contains(&kind) && is_number(number))
        })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const EMPTY: &str = "# Changelog\n\nAbout.\n\n## [Unreleased]\n";
    const FIRST: &str = "# Changelog

About.

## [Unreleased]

## [1.0.0-alpha.1] - 2026-12-25

### Added

- Two
  lines. ([#9](https://github.com/Spurwerk-HQ/Spurwerk/issues/9))
- Ten. ([#10](https://github.com/Spurwerk-HQ/Spurwerk/issues/10))
- No issue.

### Fixed

- Repaired. ([#9](https://github.com/Spurwerk-HQ/Spurwerk/issues/9))

[Unreleased]: https://github.com/Spurwerk-HQ/Spurwerk/compare/v1.0.0-alpha.1...HEAD
[1.0.0-alpha.1]: https://github.com/Spurwerk-HQ/Spurwerk/releases/tag/v1.0.0-alpha.1
";

    fn christmas() -> Date {
        Date::of(SystemTime::UNIX_EPOCH + Duration::from_hours(24 * 20_812))
    }

    fn fragment(name: &str, text: &str) -> Fragment {
        Fragment::parse(name, text).unwrap()
    }

    #[test]
    fn the_first_version_gets_sorted_sections_and_links() {
        let fragments = vec![
            fragment("slug.md", "### Added\n\n- No issue.\n"),
            fragment("9-fixed.md", "### Fixed\n\n- Repaired.\n"),
            fragment("10.md", "### Added\n\n- Ten.\n"),
            fragment("9.md", "### Added\n\n- Two\n  lines.\n"),
        ];
        let text = fold(EMPTY, fragments, "1.0.0-alpha.1", christmas()).unwrap();
        assert_eq!(text, FIRST);
    }

    #[test]
    fn a_later_version_stands_above_the_earlier_ones_and_compares_with_the_last() {
        let fragments = vec![fragment("11.md", "### Security\n\n- Safe.\n")];
        let text = fold(FIRST, fragments, "1.0.0-alpha.2", christmas()).unwrap();
        let start = "# Changelog

About.

## [Unreleased]

## [1.0.0-alpha.2] - 2026-12-25

### Security

- Safe. ([#11](https://github.com/Spurwerk-HQ/Spurwerk/issues/11))

## [1.0.0-alpha.1] - 2026-12-25
";
        assert!(text.starts_with(start), "{text}");
        let end = "- Repaired. ([#9](https://github.com/Spurwerk-HQ/Spurwerk/issues/9))

[Unreleased]: https://github.com/Spurwerk-HQ/Spurwerk/compare/v1.0.0-alpha.2...HEAD
[1.0.0-alpha.2]: https://github.com/Spurwerk-HQ/Spurwerk/compare/v1.0.0-alpha.1...v1.0.0-alpha.2
[1.0.0-alpha.1]: https://github.com/Spurwerk-HQ/Spurwerk/releases/tag/v1.0.0-alpha.1
";
        assert!(text.ends_with(end), "{text}");
    }

    #[test]
    fn the_section_of_a_version_ends_before_the_next_one() {
        let fragments = vec![fragment("11.md", "### Security\n\n- Safe.\n")];
        let text = fold(FIRST, fragments, "1.0.0-alpha.2", christmas()).unwrap();
        let newest = section(&text, "1.0.0-alpha.2").unwrap();
        assert!(newest.starts_with("\n### Security\n\n- Safe. "), "{newest}");
        assert!(!newest.contains("Repaired"), "{newest}");
        let oldest = section(&text, "1.0.0-alpha.1").unwrap().trim_end();
        assert!(oldest.ends_with("issues/9))"), "{oldest}");
        assert_eq!(section(&text, "1.0.0"), None);
    }

    #[test]
    fn a_link_that_does_not_fit_goes_on_a_line_of_its_own() {
        let name = FragmentName::Issue {
            number: 7,
            suffix: None,
        };
        let item = "x".repeat(60);
        let link = "([#7](https://github.com/Spurwerk-HQ/Spurwerk/issues/7))";
        assert_eq!(linked(&item, &name), format!("{item}\n  {link}"));
    }

    #[test]
    fn refuses_what_it_cannot_fold() {
        let fold_into = |changelog: &str, version: &str| {
            let fragments = vec![fragment("1.md", "### Added\n\n- One.\n")];
            fold(changelog, fragments, version, christmas())
        };
        let released = fold_into(FIRST, "1.0.0-alpha.1");
        assert!(matches!(released, Err(ChangelogError::Released(_))));
        let missing = fold_into("# Changelog\n", "1.0.0");
        assert!(matches!(missing, Err(ChangelogError::NoUnreleased)));
        let edited = fold_into(&format!("{EMPTY}\n- By hand.\n"), "1.0.0");
        assert!(matches!(edited, Err(ChangelogError::UnreleasedText)));
        let nothing = fold(EMPTY, Vec::new(), "1.0.0", christmas());
        assert!(matches!(nothing, Err(ChangelogError::NoFragment)));
    }

    #[test]
    fn only_versions_of_the_scheme_are_accepted() {
        for version in ["1.0.0", "1.0.0-alpha.1", "1.0.0-beta.12", "2.10.3-rc.1"] {
            assert!(is_version(version), "{version}");
        }
        for version in [
            "",
            "v1.0.0",
            "1.0",
            "1.0.0.0",
            "1.0.0-",
            "1.0.0-alpha",
            "1.0.0-alpha.01",
            "1.0.0-dev.1",
            "1.0.x",
            "01.0.0",
        ] {
            assert!(!is_version(version), "{version}");
        }
    }
}
