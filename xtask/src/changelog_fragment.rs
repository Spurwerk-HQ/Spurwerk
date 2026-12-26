// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fragments in `changelog.d/` and their rules (`changelog.d/README.md`).

use crate::repository::Repository;
use crate::repository::RepositoryError;

const FOLDER: &str = "changelog.d/";
/// The rules of the fragments, which are none themselves.
const README: &str = "README.md";
/// How a line continues the item above it.
const CONTINUATION: &str = "  ";

/// The kind of change a fragment describes, in the order of the changelog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Section {
    Added,
    Changed,
    Deprecated,
    Removed,
    Fixed,
    Security,
}

/// What a fragment's file name says, in the order of the changelog.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum FragmentName {
    Issue { number: u32, suffix: Option<String> },
    Slug(String),
}

/// A fragment that keeps every rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Fragment {
    pub(crate) name: FragmentName,
    pub(crate) section: Section,
    /// The list items without their `- `, continuation lines included.
    pub(crate) items: Vec<String>,
}

/// Why a file is not a fragment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum FragmentError {
    #[error(
        "the name is `<issue>.md`, `<issue>-<suffix>.md` or a slug of lowercase letters, digits \
         and hyphens that starts with a letter"
    )]
    Name,
    #[error("the first line is `### ` with Added, Changed, Deprecated, Removed, Fixed or Security")]
    Section,
    #[error("a blank line separates the section from the items")]
    MissingBlankLine,
    #[error("the fragment has no list item")]
    NoItem,
    #[error("a line starts an item with `- ` or continues one with two spaces")]
    Line { line: usize },
}

/// A file in the folder of the fragments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FragmentFile {
    path: String,
}

impl FragmentFile {
    /// Its path, relative to the root of the repository.
    pub(crate) fn path(&self) -> &str {
        &self.path
    }

    pub(crate) fn name(&self) -> &str {
        self.path.strip_prefix(FOLDER).unwrap_or(&self.path)
    }
}

/// Every file that has to be a fragment.
pub(crate) fn files(repository: &Repository) -> Result<Vec<FragmentFile>, RepositoryError> {
    let files = repository.files()?.into_iter();
    let files = files.filter(|path| path.strip_prefix(FOLDER).is_some_and(|name| name != README));
    Ok(files.map(|path| FragmentFile { path }).collect())
}

impl Fragment {
    /// Reads the fragment `file_name` with the content `text`.
    pub(crate) fn parse(file_name: &str, text: &str) -> Result<Self, FragmentError> {
        let name = FragmentName::parse(file_name).ok_or(FragmentError::Name)?;
        let mut lines = text.lines().zip(1..);

        let section = lines
            .next()
            .and_then(|(line, _)| line.strip_prefix("### "))
            .and_then(Section::parse)
            .ok_or(FragmentError::Section)?;
        match lines.next() {
            None => return Err(FragmentError::NoItem),
            Some(("", _)) => {}
            Some(_) => return Err(FragmentError::MissingBlankLine),
        }

        let mut items: Vec<String> = Vec::new();
        for (text, line) in lines {
            if let Some(start) = text
                .strip_prefix("- ")
                .filter(|start| !start.trim().is_empty())
            {
                items.push(start.to_owned());
            } else if let Some(item) = items.last_mut()
                && text.starts_with(CONTINUATION)
                && !text.trim().is_empty()
            {
                item.push('\n');
                item.push_str(text);
            } else {
                return Err(FragmentError::Line { line });
            }
        }
        if items.is_empty() {
            return Err(FragmentError::NoItem);
        }
        Ok(Self {
            name,
            section,
            items,
        })
    }
}

impl Section {
    const ALL: [Self; 6] = [
        Self::Added,
        Self::Changed,
        Self::Deprecated,
        Self::Removed,
        Self::Fixed,
        Self::Security,
    ];

    pub(crate) const fn title(self) -> &'static str {
        match self {
            Self::Added => "Added",
            Self::Changed => "Changed",
            Self::Deprecated => "Deprecated",
            Self::Removed => "Removed",
            Self::Fixed => "Fixed",
            Self::Security => "Security",
        }
    }

    fn parse(title: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|section| section.title() == title)
    }
}

impl FragmentName {
    fn parse(file_name: &str) -> Option<Self> {
        let stem = file_name.strip_suffix(".md")?;
        if !stem
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
        {
            return None;
        }
        if stem.starts_with(|first: char| first.is_ascii_lowercase()) {
            return Some(Self::Slug(stem.to_owned()));
        }
        let (number, suffix) = match stem.split_once('-') {
            Some((_, "")) => return None,
            Some((number, suffix)) => (number, Some(suffix.to_owned())),
            None => (stem, None),
        };
        if number.starts_with('0') {
            return None;
        }
        let number = number.parse().ok()?;
        Some(Self::Issue { number, suffix })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "### Added\n\n- One change\n  on two lines (R-NF-4).\n- Another.\n";

    fn error(file_name: &str, text: &str) -> Option<FragmentError> {
        Fragment::parse(file_name, text).err()
    }

    #[test]
    fn reads_the_section_and_the_items() {
        let fragment = Fragment::parse("42.md", TEXT).unwrap();
        assert_eq!(fragment.section, Section::Added);
        assert_eq!(
            fragment.items,
            ["One change\n  on two lines (R-NF-4).", "Another."]
        );
    }

    #[test]
    fn reads_the_names() {
        let name = |file_name: &str| Fragment::parse(file_name, TEXT).map(|parsed| parsed.name);
        assert_eq!(
            name("42.md"),
            Ok(FragmentName::Issue {
                number: 42,
                suffix: None
            })
        );
        assert_eq!(
            name("42-fixed-2.md"),
            Ok(FragmentName::Issue {
                number: 42,
                suffix: Some("fixed-2".to_owned())
            })
        );
        assert_eq!(
            name("flex-track.md"),
            Ok(FragmentName::Slug("flex-track".to_owned()))
        );
    }

    #[test]
    fn sorts_issues_by_number_and_suffix_before_slugs() {
        let mut names = ["b.md", "100.md", "9-b.md", "9.md", "9-a.md", "a.md"]
            .map(|file_name| Fragment::parse(file_name, TEXT).unwrap().name);
        names.sort();
        let issue = |number, suffix: Option<&str>| FragmentName::Issue {
            number,
            suffix: suffix.map(str::to_owned),
        };
        assert_eq!(
            names,
            [
                issue(9, None),
                issue(9, Some("a")),
                issue(9, Some("b")),
                issue(100, None),
                FragmentName::Slug("a".to_owned()),
                FragmentName::Slug("b".to_owned()),
            ]
        );
    }

    #[test]
    fn refuses_other_names() {
        for file_name in [
            "42.txt",
            "42-.md",
            "42-Fixed.md",
            "042.md",
            "0.md",
            "Flex.md",
            "-a.md",
            ".md",
            "ä.md",
        ] {
            assert_eq!(
                error(file_name, TEXT),
                Some(FragmentError::Name),
                "{file_name}"
            );
        }
    }

    #[test]
    fn refuses_other_sections() {
        for first in ["### Improved", "## Added", "Added", ""] {
            let text = TEXT.replace("### Added", first);
            assert_eq!(
                error("42.md", &text),
                Some(FragmentError::Section),
                "{first}"
            );
        }
    }

    #[test]
    fn refuses_items_directly_below_the_section() {
        assert_eq!(
            error("42.md", "### Added\n- One.\n"),
            Some(FragmentError::MissingBlankLine)
        );
    }

    #[test]
    fn refuses_a_fragment_without_items() {
        assert_eq!(error("42.md", "### Added\n\n"), Some(FragmentError::NoItem));
        assert_eq!(error("42.md", "### Added\n"), Some(FragmentError::NoItem));
    }

    #[test]
    fn refuses_other_lines_between_the_items() {
        for (text, line) in [
            ("### Added\n\n- One.\n\n- Two.\n", 4),
            ("### Added\n\n- One.\n### Fixed\n", 4),
            ("### Added\n\n  One.\n", 3),
            ("### Added\n\n- One\nmore.\n", 4),
            ("### Added\n\n- \n", 3),
        ] {
            assert_eq!(
                error("42.md", text),
                Some(FragmentError::Line { line }),
                "{text}"
            );
        }
    }
}
