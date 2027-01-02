// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `articles`.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::DataSource;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_format_article::api::ArticleValue;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::NumberValue;
use spwk_format_article::api::SourceValue;
use spwk_format_article::api::Sources;
use spwk_format_article::api::Text;
use spwk_format_article::api::Uuid;
use spwk_format_article::deserialize_tagged;
use spwk_project::api::ArticleReference;
use spwk_project::api::ArticleUse;

/// The articles that the Project uses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ArticlesPart {
    /// Each article once.
    articles: Vec<UseValue>,
}

/// What the Project keeps of an article.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum UseValue {
    /// The article itself.
    Embedded {
        /// The licence of the data as an SPDX expression; without it the user made the entry.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        licence: Option<Text>,
        /// What the values of the article rest on.
        sources: Vec<SourceValue>,
        /// The article.
        article: Box<ArticleValue>,
    },
    /// Third-party data, of which the Project holds only a reference.
    Referenced {
        /// The ID of the article, computed from its tool, manufacturer and number.
        id: Uuid,
        /// The number to look for in the user's own installation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        number: Option<NumberValue>,
        /// The program that the data belongs to.
        tool: Text,
        /// The name of the data in that program.
        collection: Text,
        /// The licence as an SPDX expression, if the data states one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        licence: Option<Text>,
        /// The SHA-256 of the file in hexadecimal digits.
        version: Text,
    },
    /// An article of which a damaged file kept only the ID.
    Lost {
        /// The ID of the article.
        id: Uuid,
    },
}

deserialize_tagged! {
    UseValue by kind {
        licence: Text,
        sources: Vec<SourceValue>,
        article: Box<ArticleValue>,
        id: Uuid,
        number: NumberValue,
        tool: Text,
        collection: Text,
        version: Text,
    }
    Embedded { sources, article; licence }
    Referenced { id, tool, collection, version; number, licence }
    Lost { id }
}

impl ArticlesPart {
    pub(crate) fn of<'a>(uses: impl Iterator<Item = &'a ArticleUse>) -> Self {
        Self {
            articles: uses.map(UseValue::from).collect(),
        }
    }

    pub(crate) fn into_uses(self) -> Result<Vec<ArticleUse>, Invalid> {
        let mut uses = BTreeMap::new();
        for article in self.articles {
            let article = ArticleUse::try_from(article)?;
            if uses.insert(article.id(), article).is_some() {
                return Err(Invalid);
            }
        }
        Ok(uses.into_values().collect())
    }
}

impl From<&ArticleUse> for UseValue {
    fn from(article: &ArticleUse) -> Self {
        match article {
            ArticleUse::Embedded(article) if article.origin.may_be_embedded() => Self::Embedded {
                licence: match &article.origin {
                    Origin::Bundled { licence } => Some(licence.as_str().into()),
                    Origin::Own | Origin::ThirdParty(_) => None,
                },
                sources: article
                    .sources
                    .iter()
                    .map(|source| source.as_ref().into())
                    .collect(),
                article: Box::new(article.as_ref().into()),
            },
            ArticleUse::Embedded(article) => Self::from(&ArticleUse::of(article)),
            ArticleUse::Referenced(ArticleReference { id, number, source }) => Self::Referenced {
                id: (*id).into(),
                number: number.as_ref().map(NumberValue::from),
                tool: source.tool.as_str().into(),
                collection: source.collection.as_str().into(),
                licence: source.licence.as_deref().map(Text::from),
                version: source.version.as_str().into(),
            },
            ArticleUse::Lost(id) => Self::Lost { id: (*id).into() },
        }
    }
}

impl TryFrom<UseValue> for ArticleUse {
    type Error = Invalid;

    fn try_from(value: UseValue) -> Result<Self, Invalid> {
        Ok(match value {
            UseValue::Embedded {
                licence,
                sources,
                article,
            } => Self::Embedded(Arc::new(embedded(licence, sources, *article)?)),
            UseValue::Referenced {
                id,
                number,
                tool,
                collection,
                licence,
                version,
            } => Self::Referenced(ArticleReference {
                id: id.try_into()?,
                number: number.map(ArticleNumber::from),
                source: ThirdPartySource {
                    tool: tool.0,
                    collection: collection.0,
                    licence: licence.map(|licence| licence.0),
                    version: version.0,
                },
            }),
            UseValue::Lost { id } => Self::Lost(id.try_into()?),
        })
    }
}

fn embedded(
    licence: Option<Text>,
    sources: Vec<SourceValue>,
    article: ArticleValue,
) -> Result<Article, Invalid> {
    let origin = match licence {
        Some(licence) => Origin::Bundled { licence: licence.0 },
        None => Origin::Own,
    };
    let sources = sources.into_iter();
    let sources = sources.map(|source| DataSource::try_from(source).map(Arc::new));
    let sources: Vec<_> = sources.collect::<Result<_, _>>()?;
    let article = article.into_article(origin, &Sources::new(&sources))?;
    if article.knows_its_sources() {
        Ok(article)
    } else {
        Err(Invalid)
    }
}
