// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a file calls the things in it.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::Arc;

use spwk_shared_kernel::api::plain_line;
use spwk_track::api::ImportedAs;

use crate::budget::Budget;
use crate::budget::Spent;
use crate::schema::Name;
use crate::value::Node;
use crate::value::ObjectId;

/// The name of the program.
pub(crate) const TOOL: &str = "AnyRail";

/// The text of a file as one line that is shown as it is written.
pub(crate) fn clean(text: &str) -> String {
    plain_line(text).trim().to_owned()
}

/// The library and the article number of a part. The file does not tell the name of the maker.
pub(crate) fn of_part(part: Node<'_>) -> Option<Arc<ImportedAs>> {
    label(part.text(Name::Library), part.text(Name::Article), "")
}

/// The titles of groups, each kind of product once.
#[derive(Clone, Debug)]
pub(crate) struct Titles<'a> {
    kinds: BTreeMap<Kind, Option<Arc<ImportedAs>>>,
    /// The first name in each list of names in several languages.
    names: BTreeMap<ObjectId, &'a str>,
    /// How many bytes more titles may have.
    bytes: Budget,
}

/// The places of the texts that make a title.
type Kind = (Option<ObjectId>, [usize; 3]);

impl Default for Titles<'_> {
    fn default() -> Self {
        Self {
            kinds: BTreeMap::new(),
            names: BTreeMap::new(),
            bytes: Budget::new(Self::MOST_BYTES),
        }
    }
}

impl<'a> Titles<'a> {
    /// The most bytes of all titles, since many kinds of products may share a name. It is as much as
    /// a whole file has.
    const MOST_BYTES: usize = 32 * 1024 * 1024;

    /// The name of a group; for a product also its maker and article number.
    ///
    /// # Errors
    ///
    /// Returns an error if the titles are too long.
    pub(crate) fn of_group(&mut self, group: Node<'a>) -> Result<Option<Arc<ImportedAs>>, Spent> {
        let names = group.object(Name::Names);
        let own = [Name::Maker, Name::Article, Name::Text].map(|name| group.text(name));
        let kind = (
            names.map(|names| names.id),
            own.map(|text| text.as_ptr().addr()),
        );
        let place = match self.kinds.entry(kind) {
            Entry::Occupied(known) => return Ok(known.get().clone()),
            Entry::Vacant(place) => place,
        };
        let name = names.map_or("", |names| {
            let name = self.names.entry(names.id);
            name.or_insert_with(|| first_name(names))
        });
        let [maker, number, text] = own;
        let name = if name.is_empty() { text } else { name };
        self.bytes.spend(maker.len() + number.len() + name.len())?;
        Ok(place.insert(label(maker, number, name)).clone())
    }
}

/// The first name in a list of names in several languages, or an empty text.
fn first_name(names: Node<'_>) -> &str {
    let names = names.pairs(Name::Texts);
    let mut names = names.filter_map(|(_language, name)| name.map(|name| name.text(Name::Text)));
    names.find(|name| !name.is_empty()).unwrap_or_default()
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
