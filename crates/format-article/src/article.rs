// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Articles.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::TrackArticle;
use spwk_shared_kernel::api::Scale;

use crate::geometry::GeometryValue;
use crate::invalid::Invalid;
use crate::measures::MeasuresValue;
use crate::values::Number;
use crate::values::Text;
use crate::values::Uuid;

/// An article.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArticleValue {
    /// The ID of the article, which never changes.
    id: Uuid,
    /// Its numbers, the preferred one first.
    numbers: Vec<NumberValue>,
    /// Its names, one per language.
    names: Vec<NameValue>,
    /// What makes it track.
    track: TrackValue,
}

/// The track of an article.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TrackValue {
    /// The number behind the colon of the scale, 87 for 1:87.
    scale: Number,
    /// The distance between the rails.
    gauge_mm: Number,
    /// The maker's measures.
    measures: MeasuresValue,
    /// The shape that the plan shows.
    geometry: GeometryValue,
}
/// A number of an article.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NumberValue {
    /// The brand on the packaging.
    brand: Text,
    /// The number as the brand writes it.
    number: Text,
    /// Whether the article is still sold under it.
    status: NumberStatusValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum NumberStatusValue {
    /// The article is sold under the number.
    Current,
    /// The article was sold under the number.
    Former,
}

/// A name in one language.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NameValue {
    /// The language tag (BCP 47).
    language: Text,
    /// The name.
    name: Text,
}

impl From<&Article> for ArticleValue {
    fn from(article: &Article) -> Self {
        let names = article.names.iter();
        let track = &article.track;
        Self {
            id: article.id.into(),
            numbers: article.numbers.iter().map(NumberValue::from).collect(),
            names: names
                .map(|(language, name)| NameValue {
                    language: language.as_str().into(),
                    name: name.as_str().into(),
                })
                .collect(),
            track: TrackValue {
                scale: Number(track.scale.ratio()),
                gauge_mm: track.gauge.into(),
                measures: (&track.measures).into(),
                geometry: (&track.geometry).into(),
            },
        }
    }
}

impl ArticleValue {
    /// The article, whose origin the file that holds it states.
    ///
    /// # Errors
    ///
    /// The error says that a value breaks the schema or contradicts another.
    pub fn into_article(self, origin: Origin) -> Result<Article, Invalid> {
        let mut names = BTreeMap::new();
        for NameValue { language, name } in self.names {
            if names.insert(language.0, name.0).is_some() {
                return Err(Invalid);
            }
        }
        let track = self.track;
        Ok(Article {
            id: self.id.try_into()?,
            numbers: self.numbers.into_iter().map(ArticleNumber::from).collect(),
            names,
            origin,
            track: TrackArticle {
                scale: Scale::new(track.scale.0).ok_or(Invalid)?,
                gauge: track.gauge_mm.length(),
                measures: track.measures.into(),
                geometry: track.geometry.try_into()?,
            },
        })
    }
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
