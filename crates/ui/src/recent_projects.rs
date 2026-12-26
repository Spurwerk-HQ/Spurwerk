// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files of the Projects that were open last.

use std::iter;

use spwk_ports_platform::api::FileLocation;

const MOST: usize = 10;

/// The files of the Projects that were open last, the newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentProjects(Vec<FileLocation>);

impl RecentProjects {
    /// The first of `files`, as many as are kept.
    #[must_use]
    pub fn new(files: impl IntoIterator<Item = FileLocation>) -> Self {
        Self(files.into_iter().take(MOST).collect())
    }

    /// The files, the newest first.
    #[must_use]
    pub fn files(&self) -> &[FileLocation] {
        &self.0
    }

    /// Puts `file` first; returns whether anything changed.
    pub(crate) fn note(&mut self, file: &FileLocation) -> bool {
        if self.0.first() == Some(file) {
            return false;
        }
        let others = self.0.iter().filter(|other| *other != file);
        *self = Self::new(iter::once(file).chain(others).cloned());
        true
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn file(number: usize) -> FileLocation {
        FileLocation::new(PathBuf::from(format!("{number}.spwk")))
    }

    #[test]
    fn a_file_is_there_once_and_the_oldest_go() {
        let mut recent = RecentProjects::default();
        for number in 0..=MOST {
            assert!(recent.note(&file(number)));
        }
        assert!(!recent.note(&file(MOST)));
        assert_eq!(recent.files().len(), MOST);
        assert!(!recent.files().contains(&file(0)));
        assert!(recent.note(&file(5)));
        assert_eq!(recent.files().first(), Some(&file(5)));
        assert_eq!(recent.files().len(), MOST);
    }
}
