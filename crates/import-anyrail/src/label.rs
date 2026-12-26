// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a file calls the things in it.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_track::api::ImportedAs;

use crate::schema::Name;
use crate::value::Node;
use crate::value::ObjectId;

/// The name of the program.
pub(crate) const TOOL: &str = "AnyRail";

/// The text of a file without control characters.
pub(crate) fn clean(text: &str) -> String {
    let letters = text.chars().filter(|letter| !letter.is_control());
    letters.collect::<String>().trim().to_owned()
}

/// The library and the article number of a part. The file does not tell the name of the maker.
pub(crate) fn of_part(part: Node<'_>) -> Option<Arc<ImportedAs>> {
    label(part.text(Name::Library), part.text(Name::Article), "")
}

/// The titles of groups, each kind of product once.
#[derive(Clone, Debug, Default)]
pub(crate) struct Titles(BTreeMap<Kind, Option<Arc<ImportedAs>>>);

/// The places of the texts that make a title.
type Kind = (Option<ObjectId>, [usize; 3]);

impl Titles {
    /// The name of a group; for a product also its maker and article number.
    pub(crate) fn of_group(&mut self, group: Node<'_>) -> Option<Arc<ImportedAs>> {
        let names = group.object(Name::Names);
        let own = [Name::Maker, Name::Article, Name::Text].map(|name| group.text(name));
        let kind = (
            names.map(|names| names.id),
            own.map(|text| text.as_ptr().addr()),
        );
        let title = self.0.entry(kind).or_insert_with(|| {
            let names = names.into_iter().flat_map(|names| names.pairs(Name::Texts));
            let mut names =
                names.filter_map(|(_language, name)| name.map(|name| name.text(Name::Text)));
            let name = names.find(|name| !name.is_empty());
            let [maker, number, text] = own;
            label(maker, number, name.unwrap_or(text))
        });
        title.clone()
    }
}

fn label(brand: &str, number: &str, name: &str) -> Option<Arc<ImportedAs>> {
    let [brand, number, name] = [brand, number, name].map(clean);
    let is_named = [&brand, &number, &name].iter().any(|text| !text.is_empty());
    is_named.then(|| {
        Arc::new(ImportedAs {
            tool: TOOL.to_owned(),
            brand,
            number,
            name,
        })
    })
}
