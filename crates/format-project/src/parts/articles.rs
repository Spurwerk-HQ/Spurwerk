// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `articles`.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleNumber;
#[cfg(test)]
use spwk_catalogue::api::GREATEST_GAUGE;
#[cfg(test)]
use spwk_catalogue::api::LEAST_GAUGE;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::is_gauge;
use spwk_project::api::ArticleReference;
use spwk_project::api::ArticleUse;
use spwk_shared_kernel::api::Scale;

use crate::parts::Invalid;
use crate::parts::geometry::GeometryValue;
use crate::parts::measures::MeasuresValue;
use crate::parts::tagged::deserialize_tagged;
use crate::parts::values::Millimetres;
use crate::parts::values::Number;
use crate::parts::values::Text;
use crate::parts::values::Uuid;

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
        /// The ID of the article, which never changes.
        id: Uuid,
        /// Its numbers, the preferred one first.
        numbers: Vec<NumberValue>,
        /// Its names, one per language.
        names: Vec<NameValue>,
        /// The licence of the data as an SPDX expression; without it the user made the entry.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        licence: Option<Text>,
        /// The number behind the colon of the scale, 87 for 1:87.
        scale: Number,
        /// The distance between the rails in millimetres.
        #[cfg_attr(test, schemars(extend(
            "minimum" = LEAST_GAUGE.millimetres(),
            "maximum" = GREATEST_GAUGE.millimetres()
        )))]
        gauge: Millimetres,
        /// The maker's measures.
        measures: Box<MeasuresValue>,
        /// The shape that the plan shows.
        geometry: GeometryValue,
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
        id: Uuid,
        numbers: Vec<NumberValue>,
        names: Vec<NameValue>,
        licence: Text,
        scale: Number,
        gauge: Millimetres,
        measures: Box<MeasuresValue>,
        geometry: GeometryValue,
        number: NumberValue,
        tool: Text,
        collection: Text,
        version: Text,
    }
    Embedded { id, numbers, names, scale, gauge, measures, geometry; licence }
    Referenced { id, tool, collection, version; number, licence }
    Lost { id }
}

/// A number of an article.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct NumberValue {
    /// The brand on the packaging.
    brand: Text,
    /// The number as the brand writes it.
    number: Text,
    /// Whether the article is still sold under it.
    status: NumberStatusValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) enum NumberStatusValue {
    /// The article is sold under the number.
    Current,
    /// The article was sold under the number.
    Former,
}

/// A name in one language.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct NameValue {
    /// The language tag (BCP 47).
    language: Text,
    /// The name.
    name: Text,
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
            ArticleUse::Embedded(article) if article.origin.may_be_embedded() => {
                Self::from(article.as_ref())
            }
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

impl From<&Article> for UseValue {
    fn from(article: &Article) -> Self {
        let names = article.names.iter();
        let track = &article.track;
        Self::Embedded {
            id: article.id.into(),
            numbers: article.numbers.iter().map(NumberValue::from).collect(),
            names: names
                .map(|(language, name)| NameValue {
                    language: language.as_str().into(),
                    name: name.as_str().into(),
                })
                .collect(),
            licence: match &article.origin {
                Origin::Bundled { licence } => Some(licence.as_str().into()),
                Origin::Own | Origin::ThirdParty(_) => None,
            },
            scale: Number(track.scale.ratio()),
            gauge: track.gauge.into(),
            measures: Box::new((&track.measures).into()),
            geometry: (&track.geometry).into(),
        }
    }
}

impl TryFrom<UseValue> for ArticleUse {
    type Error = Invalid;

    fn try_from(value: UseValue) -> Result<Self, Invalid> {
        Ok(match value {
            UseValue::Embedded {
                id,
                numbers,
                names,
                licence,
                scale,
                gauge,
                measures,
                geometry,
            } => Self::Embedded(Arc::new(Article {
                id: id.try_into()?,
                numbers: numbers.into_iter().map(ArticleNumber::from).collect(),
                names: by_language(names)?,
                origin: match licence {
                    Some(licence) => Origin::Bundled { licence: licence.0 },
                    None => Origin::Own,
                },
                track: TrackArticle {
                    scale: Scale::new(scale.0).ok_or(Invalid)?,
                    gauge: Some(gauge.length())
                        .filter(|gauge| is_gauge(*gauge))
                        .ok_or(Invalid)?,
                    measures: (*measures).into(),
                    geometry: geometry.try_into()?,
                },
            })),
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

fn by_language(values: Vec<NameValue>) -> Result<BTreeMap<String, String>, Invalid> {
    let mut names = BTreeMap::new();
    for NameValue { language, name } in values {
        if names.insert(language.0, name.0).is_some() {
            return Err(Invalid);
        }
    }
    Ok(names)
}

impl From<&ArticleNumber> for NumberValue {
    fn from(number: &ArticleNumber) -> Self {
        Self {
            brand: number.brand.as_str().into(),
            number: number.number.as_str().into(),
            status: match number.status {
                NumberStatus::Current => NumberStatusValue::Current,
                NumberStatus::Former => NumberStatusValue::Former,
            },
        }
    }
}

impl From<NumberValue> for ArticleNumber {
    fn from(value: NumberValue) -> Self {
        Self {
            brand: value.brand.0,
            number: value.number.0,
            status: match value.status {
                NumberStatusValue::Current => NumberStatus::Current,
                NumberStatusValue::Former => NumberStatus::Former,
            },
        }
    }
}
