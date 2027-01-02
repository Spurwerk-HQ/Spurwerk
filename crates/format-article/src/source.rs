// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What values rest on.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::DataSource;
use spwk_catalogue::api::SourceKind;
use spwk_shared_kernel::api::WebAddress;

use crate::invalid::Invalid;
use crate::values::Text;

/// An entry in a list of sources.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SourceValue {
    /// The name by which values refer to it, once in the list.
    key: Text,
    /// What it is.
    kind: SourceKindValue,
    /// What it is called.
    title: Text,
    /// The edition or issue, if it states one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    edition: Option<Text>,
    /// Its address on the web, which starts with `https://` or `http://`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    address: Option<Text>,
}

/// The sources that a file lists, for its articles to look up.
#[derive(Clone, Debug)]
pub struct Sources<'a> {
    list: &'a [Arc<DataSource>],
    /// The place in the list of the first source with each key.
    places: BTreeMap<&'a str, usize>,
}

impl<'a> Sources<'a> {
    /// The sources in `list`.
    #[must_use]
    pub fn new(list: &'a [Arc<DataSource>]) -> Self {
        let mut places = BTreeMap::new();
        for (place, source) in list.iter().enumerate() {
            places.entry(source.key.as_str()).or_insert(place);
        }
        Self { list, places }
    }

    /// The first with each of `keys`, in the order of the list.
    pub(crate) fn with_keys<'k>(
        &self,
        keys: impl Iterator<Item = &'k str>,
    ) -> Vec<Arc<DataSource>> {
        let places = keys.filter_map(|key| self.places.get(key).copied());
        let places: BTreeSet<_> = places.collect();
        let sources = places.into_iter().filter_map(|place| self.list.get(place));
        sources.cloned().collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum SourceKindValue {
    /// Data that the maker gave with its consent.
    Manufacturer,
    /// The product itself.
    Product,
    /// The packaging of the product.
    Packaging,
    /// The instructions of the product.
    Instructions,
    /// The page of the product on the maker's website.
    ProductPage,
    /// A geometry brochure, track-plan book or catalogue of the maker.
    RangeOverview,
    /// A measurement of the product by a contributor.
    Measurement,
    /// Other values of the same article.
    Derived,
}

impl From<SourceKind> for SourceKindValue {
    fn from(kind: SourceKind) -> Self {
        match kind {
            SourceKind::Manufacturer => Self::Manufacturer,
            SourceKind::Product => Self::Product,
            SourceKind::Packaging => Self::Packaging,
            SourceKind::Instructions => Self::Instructions,
            SourceKind::ProductPage => Self::ProductPage,
            SourceKind::RangeOverview => Self::RangeOverview,
            SourceKind::Measurement => Self::Measurement,
            SourceKind::Derived | _ => Self::Derived,
        }
    }
}

impl From<SourceKindValue> for SourceKind {
    fn from(kind: SourceKindValue) -> Self {
        match kind {
            SourceKindValue::Manufacturer => Self::Manufacturer,
            SourceKindValue::Product => Self::Product,
            SourceKindValue::Packaging => Self::Packaging,
            SourceKindValue::Instructions => Self::Instructions,
            SourceKindValue::ProductPage => Self::ProductPage,
            SourceKindValue::RangeOverview => Self::RangeOverview,
            SourceKindValue::Measurement => Self::Measurement,
            SourceKindValue::Derived => Self::Derived,
        }
    }
}

impl From<&DataSource> for SourceValue {
    fn from(source: &DataSource) -> Self {
        let address = source.address.as_ref();
        Self {
            key: source.key.as_str().into(),
            kind: source.kind.into(),
            title: source.title.as_str().into(),
            edition: source.edition.as_deref().map(Text::from),
            address: address.map(|address| address.as_str().into()),
        }
    }
}

impl TryFrom<SourceValue> for DataSource {
    type Error = Invalid;

    fn try_from(value: SourceValue) -> Result<Self, Invalid> {
        let address = value.address.map(|address| {
            let parsed = WebAddress::parse(&address.0);
            let is_same = |parsed: &WebAddress| parsed.as_str() == address.0;
            parsed.filter(is_same).ok_or(Invalid)
        });
        Ok(Self {
            key: value.key.0,
            kind: value.kind.into(),
            title: value.title.0,
            edition: value.edition.map(|edition| edition.0),
            address: address.transpose()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(key: &str, title: &str) -> DataSource {
        DataSource {
            key: key.to_owned(),
            kind: SourceKind::Product,
            title: title.to_owned(),
            edition: None,
            address: None,
        }
    }

    #[test]
    fn a_key_names_one_source_however_often_it_is_listed() {
        let list = [
            source("b", "first"),
            source("a", "only"),
            source("b", "second"),
            source("c", "not asked for"),
        ]
        .map(Arc::new);
        let found = Sources::new(&list).with_keys(["a", "b", "b"].into_iter());
        let titles = found.iter().map(|source| source.title.as_str());
        assert_eq!(titles.collect::<Vec<_>>(), ["first", "only"]);
    }
}
