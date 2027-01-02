// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts that a list from a file names (R-IO-7).

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_shared_kernel::api::ArticleKey;

/// A part with the words of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedPart {
    /// The brand.
    pub brand: String,
    /// The article number.
    pub number: String,
    /// What the file calls it; empty where it does not say.
    pub name: String,
    /// How many the file holds, or `None` if it does not say.
    pub quantity: Option<usize>,
    /// Every brand and number under which the article is or was sold, as far as they are known.
    pub keys: Vec<ArticleKey>,
    /// The article, if it is known and its name may stand in files.
    pub article: Option<Arc<Article>>,
}

impl ListedPart {
    /// What the file calls the part, or else what its article is called in `language`.
    #[must_use]
    pub fn name_in(&self, language: &str) -> Option<&str> {
        if !self.name.is_empty() {
            return Some(&self.name);
        }
        self.article.as_ref()?.name(language)
    }
}

/// The parts of one file, each article once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListedParts {
    /// The name of the file without its folder.
    pub file: String,
    /// The parts in the order of the file.
    pub parts: Vec<ListedPart>,
}
