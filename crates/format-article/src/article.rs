// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Articles.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::DataSource;
use spwk_catalogue::api::Evidence;
#[cfg(feature = "schema")]
use spwk_catalogue::api::GREATEST_GAUGE;
use spwk_catalogue::api::GeometryOrigin;
#[cfg(feature = "schema")]
use spwk_catalogue::api::LEAST_GAUGE;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::TrackSystemId;
use spwk_catalogue::api::is_gauge;
use spwk_shared_kernel::api::Scale;

use crate::geometry::GeometryValue;
use crate::invalid::Invalid;
use crate::measure_value::EvidenceValue;
use crate::measures::MeasuresValue;
use crate::names::NamesValue;
use crate::values::Millimetres;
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
    names: NamesValue,
    /// The ID of the article that took its place in the range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replaced_by: Option<Uuid>,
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
    #[cfg_attr(feature = "schema", schemars(extend(
        "minimum" = LEAST_GAUGE.millimetres(),
        "maximum" = GREATEST_GAUGE.millimetres()
    )))]
    gauge_mm: Millimetres,
    /// The IDs of the track systems that it fits; the articles of other programs name none.
    track_systems: Vec<Uuid>,
    /// The maker's measures.
    measures: MeasuresValue,
    /// The shape that the plan shows.
    geometry: GeometryValue,
    /// Where the shape comes from.
    geometry_origin: GeometryOriginValue,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum GeometryOriginValue {
    /// The measures fix it.
    Derived,
    /// A source of its own states it.
    Stated {
        /// What it rests on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evidence: Option<EvidenceValue>,
    },
}

impl From<&GeometryOrigin> for GeometryOriginValue {
    fn from(origin: &GeometryOrigin) -> Self {
        match origin {
            GeometryOrigin::Derived => Self::Derived,
            GeometryOrigin::Stated(evidence) => Self::Stated {
                evidence: evidence.as_ref().map(EvidenceValue::from),
            },
        }
    }
}

impl From<GeometryOriginValue> for GeometryOrigin {
    fn from(origin: GeometryOriginValue) -> Self {
        match origin {
            GeometryOriginValue::Derived => Self::Derived,
            GeometryOriginValue::Stated { evidence } => Self::Stated(evidence.map(Evidence::from)),
        }
    }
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

impl From<&Article> for ArticleValue {
    fn from(article: &Article) -> Self {
        let track = &article.track;
        Self {
            id: article.id.into(),
            numbers: article.numbers.iter().map(NumberValue::from).collect(),
            names: (&article.names).into(),
            replaced_by: article.replaced_by.map(Uuid::from),
            track: TrackValue {
                scale: Number(track.scale.ratio()),
                gauge_mm: track.gauge.into(),
                track_systems: track.systems.iter().copied().map(Uuid::from).collect(),
                measures: (&track.measures).into(),
                geometry: (&track.geometry).into(),
                geometry_origin: (&track.geometry_origin).into(),
            },
        }
    }
}

impl ArticleValue {
    /// The article, whose origin the file that holds it states. It keeps those of the file's
    /// `sources` that its values refer to.
    ///
    /// # Errors
    ///
    /// The error says that a value breaks the schema or contradicts another.
    pub fn into_article(self, origin: Origin, sources: &[DataSource]) -> Result<Article, Invalid> {
        let track = self.track;
        let systems = track.track_systems.into_iter().map(TrackSystemId::try_from);
        let replaced_by = self.replaced_by.map(ArticleId::try_from);
        let mut article = Article {
            id: self.id.try_into()?,
            numbers: self.numbers.into_iter().map(ArticleNumber::from).collect(),
            names: self.names.try_into()?,
            origin,
            replaced_by: replaced_by.transpose()?,
            sources: Vec::new(),
            track: TrackArticle {
                scale: Scale::new(track.scale.0).ok_or(Invalid)?,
                gauge: Some(track.gauge_mm.length())
                    .filter(|gauge| is_gauge(*gauge))
                    .ok_or(Invalid)?,
                systems: systems.collect::<Result<_, _>>()?,
                measures: track.measures.into(),
                geometry: track.geometry.try_into()?,
                geometry_origin: track.geometry_origin.into(),
            },
        };
        let used: BTreeSet<_> = article.evidence().map(|one| one.source.as_str()).collect();
        let used_sources = sources
            .iter()
            .filter(|source| used.contains(source.key.as_str()));
        article.sources = used_sources.cloned().collect();
        Ok(article)
    }

    /// The first number and brand, to name the article in a message.
    #[must_use]
    pub fn label(&self) -> String {
        self.numbers.first().map_or_else(String::new, |number| {
            format!("{} {}", number.brand.0, number.number.0)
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
