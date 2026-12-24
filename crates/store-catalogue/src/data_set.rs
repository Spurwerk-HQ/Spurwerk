// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The JSON of a data set.

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::DataSetId;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_format_article::api::ArticleValue;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::Text;
use spwk_format_article::api::Uuid;

const FORMAT: &str = "org.spurwerk.catalogue";
const SCHEMA_VERSION: u32 = 1;
/// The digits of a SHA-256.
const DIGEST_LENGTH: usize = 64;

/// Articles of one origin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DataSet {
    /// Always `org.spurwerk.catalogue`.
    format: Text,
    /// The version of this format.
    schema_version: u32,
    /// The ID of the data set.
    id: Uuid,
    /// Where all its articles come from.
    origin: OriginValue,
    /// The articles by brand and number, each once.
    articles: Vec<ArticleValue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum OriginValue {
    /// The user imported a file of another program.
    Imported {
        /// The program that the data belongs to.
        tool: Text,
        /// The name of the data in that program.
        collection: Text,
        /// The licence as an SPDX expression, if the data states one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        licence: Option<Text>,
        /// The SHA-256 of the file in lower-case hexadecimal digits.
        #[cfg_attr(test, schemars(regex(pattern = "^[0-9a-f]{64}$")))]
        sha256: Text,
        /// Counts the imports of a Catalogue: a later one has a greater number.
        order: u32,
    },
}

/// The two members that every version of the format has.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Head {
    format: String,
    schema_version: u32,
}

/// Why a file is no data set for this program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// A newer version of the program wrote it.
    Newer,
    /// It breaks the schema.
    Damaged,
}

impl From<Invalid> for Refusal {
    fn from(_: Invalid) -> Self {
        Self::Damaged
    }
}

/// The JSON of `import`, which is the import with the number `order`.
pub(crate) fn write(import: &ImportedSet, order: u32) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&DataSet::new(import, order))
}

/// The import in `json` and its number.
pub(crate) fn read(json: &[u8]) -> Result<(ImportedSet, u32), Refusal> {
    let head: Head = serde_json::from_slice(json).or(Err(Refusal::Damaged))?;
    if head.format != FORMAT {
        return Err(Refusal::Damaged);
    }
    if head.schema_version > SCHEMA_VERSION {
        return Err(Refusal::Newer);
    }
    let set: DataSet = serde_json::from_slice(json).or(Err(Refusal::Damaged))?;
    Ok(set.into_import()?)
}

impl DataSet {
    pub(crate) fn new(import: &ImportedSet, order: u32) -> Self {
        let source = import.source();
        let mut articles: Vec<_> = import.articles().collect();
        articles.sort_by_key(|article| {
            let number = article.number();
            let name = number.map(|number| (number.brand.as_str(), number.number.as_str()));
            (name, article.id)
        });
        let articles = articles.into_iter();
        Self {
            format: FORMAT.into(),
            schema_version: SCHEMA_VERSION,
            id: import.id().into(),
            origin: OriginValue::Imported {
                tool: source.tool.as_str().into(),
                collection: source.collection.as_str().into(),
                licence: source.licence.as_deref().map(Text::from),
                sha256: source.version.as_str().into(),
                order,
            },
            articles: articles
                .map(|article| ArticleValue::from(article.as_ref()))
                .collect(),
        }
    }

    fn into_import(self) -> Result<(ImportedSet, u32), Invalid> {
        let OriginValue::Imported {
            tool,
            collection,
            licence,
            sha256,
            order,
        } = self.origin;
        let is_digest = |text: &str| {
            let is_digit = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
            text.len() == DIGEST_LENGTH && text.bytes().all(is_digit)
        };
        if !is_digest(&sha256.0) {
            return Err(Invalid);
        }
        let source = ThirdPartySource {
            tool: tool.0,
            collection: collection.0,
            licence: licence.map(|licence| licence.0),
            version: sha256.0,
        };
        let count = self.articles.len();
        let articles = self.articles.into_iter();
        let articles = articles
            .map(|article| article.into_article(Origin::ThirdParty(source.clone())))
            .collect::<Result<Vec<Article>, Invalid>>()?;
        let import = ImportedSet::new(source, articles);
        let id: DataSetId = self.id.try_into()?;
        if id != import.id() || import.articles().len() != count {
            return Err(Invalid);
        }
        Ok((import, order))
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::sample_track_articles;

    use super::*;
    use crate::sample;

    #[test]
    fn articles_of_every_kind_survive_writing() {
        let source = sample::import('a').source().clone();
        let articles = sample_track_articles().into_iter().map(|article| Article {
            origin: Origin::ThirdParty(source.clone()),
            ..article
        });
        let import = ImportedSet::new(source.clone(), articles);
        let json = write(&import, 1).unwrap();
        assert_eq!(read(&json), Ok((import, 1)));
    }
}
