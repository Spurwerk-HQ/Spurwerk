// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The JSON of a data set (`docs/spec/catalogue/`).

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::MeasuresError;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::SetFault;
use spwk_format_article::api::ArticleValue;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::SourceValue;
use spwk_format_article::api::Sources;
use spwk_format_article::api::Text;
use spwk_format_article::api::TrackSystemValue;
use spwk_format_article::api::Uuid;
use spwk_format_article::deserialize_tagged;

const FORMAT: &str = "org.spurwerk.catalogue";
/// The version of what the file of a data set holds.
pub const SCHEMA_VERSION: u32 = 1;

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
    pub(crate) id: Uuid,
    /// Where all its articles come from.
    pub(crate) origin: OriginValue,
    /// What the values rest on, by key.
    pub(crate) sources: Vec<SourceValue>,
    /// The track systems by brand and name.
    pub(crate) track_systems: Vec<TrackSystemValue>,
    /// The articles by brand and number, each once.
    pub(crate) articles: Vec<ArticleValue>,
}

/// Where the articles of a data set come from.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum OriginValue {
    /// Our own data about the articles of one company.
    Published {
        /// The company.
        company: Text,
        /// The licence as an SPDX expression.
        licence: Text,
        /// The day on which the range of the company was last compared with the data, as RFC 3339
        /// writes a date.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        range_checked: Option<Text>,
    },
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

deserialize_tagged! {
    OriginValue by kind {
        company: Text,
        licence: Text,
        range_checked: Text,
        tool: Text,
        collection: Text,
        sha256: Text,
        order: u32,
    }
    Published { company, licence; range_checked }
    Imported { tool, collection, sha256, order; licence }
}

/// The two members that every version of the format has.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Head {
    format: String,
    schema_version: u32,
}

/// Why a file is no data set for this program.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum DataSetError {
    /// The file is no data set of a Catalogue.
    #[error("the file is no data set of a Catalogue")]
    Foreign,
    /// A newer version of the program wrote it.
    #[error("a newer version of Spurwerk wrote the data set")]
    Newer,
    /// It breaks the schema; the text says where.
    #[error("the data set breaks the format: {0}")]
    Schema(String),
    /// Values of an article or track system contradict each other or are out of range.
    #[error("the entry \"{0}\" holds a value that is not possible")]
    Entry(String),
    /// The measures of an article give no geometry.
    #[error("{article}: {error}; state the geometry with a source of its own")]
    NotDerivable {
        /// The article.
        article: String,
        /// Why there is none.
        error: MeasuresError,
    },
    /// It holds articles of another origin than expected.
    #[error("the data set is of another kind")]
    Origin,
    /// Entries of the data set contradict each other.
    #[error(transparent)]
    Fault(#[from] SetFault),
}

impl DataSet {
    /// The data set with `articles` in their order.
    pub(crate) fn new<'a>(
        id: Uuid,
        origin: OriginValue,
        articles: impl Iterator<Item = &'a Article>,
    ) -> Self {
        let mut articles: Vec<_> = articles.collect();
        articles.sort_by_key(|article| {
            let number = article.number();
            let name = number.map(|number| (number.brand.as_str(), number.number.as_str()));
            (name, article.id)
        });
        Self {
            format: FORMAT.into(),
            schema_version: SCHEMA_VERSION,
            id,
            origin,
            sources: Vec::new(),
            track_systems: Vec::new(),
            articles: articles.into_iter().map(ArticleValue::from).collect(),
        }
    }

    /// The data set in `json`, as far as the schema tells whether it is one.
    pub(crate) fn read(json: &[u8]) -> Result<Self, DataSetError> {
        let broken = |error: serde_json::Error| DataSetError::Schema(error.to_string());
        let head: Head = serde_json::from_slice(json).map_err(broken)?;
        if head.format != FORMAT {
            return Err(DataSetError::Foreign);
        }
        if head.schema_version > SCHEMA_VERSION {
            return Err(DataSetError::Newer);
        }
        serde_json::from_slice(json).map_err(broken)
    }
}

/// The article in `value` with what it refers to in `sources`.
pub(crate) fn article(
    value: ArticleValue,
    origin: Origin,
    sources: &Sources<'_>,
) -> Result<Article, DataSetError> {
    let label = value.label();
    let article = value.into_article(origin, sources);
    article.map_err(|Invalid| DataSetError::Entry(label))
}
