// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The text that names an article.

use spwk_shared_kernel::api::plain_line;

/// What a title says about an article.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Title {
    pub(crate) brand: String,
    pub(crate) description: String,
    pub(crate) number: String,
}

impl Title {
    /// Reads the maker, the description and the number between tabs; a title of one field is a
    /// description without its maker.
    pub(crate) fn new(title: &str) -> Self {
        let fields = title.split('\t');
        let mut fields = fields.map(|field| plain_line(field).trim().to_owned());
        let mut next = || fields.next().unwrap_or_default();
        let (first, second, number) = (next(), next(), next());
        let (brand, description) = if second.is_empty() && number.is_empty() {
            (String::new(), first)
        } else {
            (first, second)
        };
        Self {
            brand,
            description,
            number,
        }
    }

    /// The maker, the description and the number.
    pub(crate) fn fields(&self) -> [&str; 3] {
        [&self.brand, &self.description, &self.number]
    }
}
