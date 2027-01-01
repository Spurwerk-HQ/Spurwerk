// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part `articles`.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Evidence;
use spwk_catalogue::api::EvidenceStatus;
#[cfg(test)]
use spwk_catalogue::api::GREATEST_GAUGE;
#[cfg(test)]
use spwk_catalogue::api::LEAST_GAUGE;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_catalogue::api::is_gauge;
use spwk_geometry::api::Side;
use spwk_project::api::ArticleReference;
use spwk_project::api::ArticleUse;
use spwk_shared_kernel::api::Scale;

use crate::parts::Invalid;
use crate::parts::geometry::GeometryValue;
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum UseValue {
    /// The article itself.
    Embedded(Box<ArticleValue>),
    /// Third-party data, of which the Project holds only a reference.
    Referenced(ReferenceValue),
    /// An article of which a damaged file kept only the ID.
    Lost(LostValue),
}

/// An article.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ArticleValue {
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
    measures: MeasuresValue,
    /// The shape that the plan shows.
    geometry: GeometryValue,
}

/// A reference to an article of third-party data.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReferenceValue {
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
}

/// The ID of an article whose data are lost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LostValue {
    /// The ID of the article.
    id: Uuid,
}

/// A number of an article.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NumberValue {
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
enum NumberStatusValue {
    /// The article is sold under the number.
    Current,
    /// The article was sold under the number.
    Former,
}

/// A name in one language.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NameValue {
    /// The language tag (BCP 47).
    language: Text,
    /// The name.
    name: Text,
}

/// The measures of an article by its kind. Lengths are in millimetres, angles in radians.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum MeasuresValue {
    /// A straight.
    Straight {
        /// The length along the centre line.
        length: MeasureValue<Millimetres>,
    },
    /// A curve.
    Curve {
        /// The radius of the centre line.
        radius: MeasureValue<Millimetres>,
        /// The turn from end to end.
        angle: MeasureValue<Number>,
    },
    /// A turnout with a straight main track.
    Turnout {
        /// The length of the main track.
        length: MeasureValue<Millimetres>,
        /// The way along the main track to the start of the curve.
        lead: MeasureValue<Millimetres>,
        /// The radius of the diverging track.
        radius: MeasureValue<Millimetres>,
        /// The turn of the diverging track.
        angle: MeasureValue<Number>,
        /// The side to which the track diverges.
        side: SideValue,
    },
    /// Track that is bent and cut on the layout.
    Flex {
        /// The length as sold.
        length: MeasureValue<Millimetres>,
    },
    /// Any other track.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum SideValue {
    /// To the left, seen from the points.
    Left,
    /// To the right, seen from the points.
    Right,
}

/// A measure, or the statement that there is none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    deny_unknown_fields,
    bound(deserialize = "N: Deserialize<'de>")
)]
enum MeasureValue<N> {
    /// The measure is known.
    Known {
        /// The measure.
        value: N,
        /// What it rests on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evidence: Option<EvidenceValue>,
    },
    /// No source states it.
    Unknown,
    /// The article cannot have it.
    Inapplicable,
}

/// What a measure rests on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EvidenceValue {
    /// The source.
    source: Text,
    /// The day on which it was checked, as RFC 3339 writes a date.
    checked: Text,
    /// Whether a second look confirmed it.
    status: EvidenceStatusValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum EvidenceStatusValue {
    /// The value waits for its confirmation.
    Provisional,
    /// The value is confirmed.
    Confirmed,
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
                Self::Embedded(Box::new(article.as_ref().into()))
            }
            ArticleUse::Embedded(article) => Self::from(&ArticleUse::of(article)),
            ArticleUse::Referenced(reference) => Self::Referenced(reference.into()),
            ArticleUse::Lost(id) => Self::Lost(LostValue { id: (*id).into() }),
        }
    }
}

impl TryFrom<UseValue> for ArticleUse {
    type Error = Invalid;

    fn try_from(value: UseValue) -> Result<Self, Invalid> {
        Ok(match value {
            UseValue::Embedded(article) => Self::Embedded(Arc::new((*article).try_into()?)),
            UseValue::Referenced(reference) => Self::Referenced(reference.try_into()?),
            UseValue::Lost(LostValue { id }) => Self::Lost(id.try_into()?),
        })
    }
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
            licence: match &article.origin {
                Origin::Bundled { licence } => Some(licence.as_str().into()),
                Origin::Own | Origin::ThirdParty(_) => None,
            },
            scale: Number(track.scale.ratio()),
            gauge: track.gauge.into(),
            measures: (&track.measures).into(),
            geometry: (&track.geometry).into(),
        }
    }
}

impl TryFrom<ArticleValue> for Article {
    type Error = Invalid;

    fn try_from(value: ArticleValue) -> Result<Self, Invalid> {
        let mut names = BTreeMap::new();
        for NameValue { language, name } in value.names {
            if names.insert(language.0, name.0).is_some() {
                return Err(Invalid);
            }
        }
        Ok(Self {
            id: value.id.try_into()?,
            numbers: value.numbers.into_iter().map(ArticleNumber::from).collect(),
            names,
            origin: match value.licence {
                Some(licence) => Origin::Bundled { licence: licence.0 },
                None => Origin::Own,
            },
            track: TrackArticle {
                scale: Scale::new(value.scale.0).ok_or(Invalid)?,
                gauge: Some(value.gauge.length())
                    .filter(|gauge| is_gauge(*gauge))
                    .ok_or(Invalid)?,
                measures: value.measures.into(),
                geometry: value.geometry.try_into()?,
            },
        })
    }
}

impl From<&ArticleReference> for ReferenceValue {
    fn from(reference: &ArticleReference) -> Self {
        let source = &reference.source;
        Self {
            id: reference.id.into(),
            number: reference.number.as_ref().map(NumberValue::from),
            tool: source.tool.as_str().into(),
            collection: source.collection.as_str().into(),
            licence: source.licence.as_deref().map(Text::from),
            version: source.version.as_str().into(),
        }
    }
}

impl TryFrom<ReferenceValue> for ArticleReference {
    type Error = Invalid;

    fn try_from(value: ReferenceValue) -> Result<Self, Invalid> {
        Ok(Self {
            id: value.id.try_into()?,
            number: value.number.map(ArticleNumber::from),
            source: ThirdPartySource {
                tool: value.tool.0,
                collection: value.collection.0,
                licence: value.licence.map(|licence| licence.0),
                version: value.version.0,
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

impl From<&Measures> for MeasuresValue {
    fn from(measures: &Measures) -> Self {
        match measures {
            Measures::Straight { length } => Self::Straight {
                length: length.into(),
            },
            Measures::Curve { radius, angle } => Self::Curve {
                radius: radius.into(),
                angle: angle.into(),
            },
            Measures::Turnout {
                length,
                lead,
                radius,
                angle,
                side,
            } => Self::Turnout {
                length: length.into(),
                lead: lead.into(),
                radius: radius.into(),
                angle: angle.into(),
                side: match side {
                    Side::Left => SideValue::Left,
                    Side::Right => SideValue::Right,
                },
            },
            Measures::Flex { length } => Self::Flex {
                length: length.into(),
            },
            Measures::Other | _ => Self::Other,
        }
    }
}

impl From<MeasuresValue> for Measures {
    fn from(value: MeasuresValue) -> Self {
        match value {
            MeasuresValue::Straight { length } => Self::Straight {
                length: length.read(Millimetres::length),
            },
            MeasuresValue::Curve { radius, angle } => Self::Curve {
                radius: radius.read(Millimetres::length),
                angle: angle.read(Number::angle),
            },
            MeasuresValue::Turnout {
                length,
                lead,
                radius,
                angle,
                side,
            } => Self::Turnout {
                length: length.read(Millimetres::length),
                lead: lead.read(Millimetres::length),
                radius: radius.read(Millimetres::length),
                angle: angle.read(Number::angle),
                side: match side {
                    SideValue::Left => Side::Left,
                    SideValue::Right => Side::Right,
                },
            },
            MeasuresValue::Flex { length } => Self::Flex {
                length: length.read(Millimetres::length),
            },
            MeasuresValue::Other => Self::Other,
        }
    }
}

impl<T: Copy + Into<N>, N> From<&Value<T>> for MeasureValue<N> {
    fn from(value: &Value<T>) -> Self {
        match value {
            Value::Known { value, evidence } => Self::Known {
                value: (*value).into(),
                evidence: evidence.as_ref().map(EvidenceValue::from),
            },
            Value::Unknown => Self::Unknown,
            Value::Inapplicable => Self::Inapplicable,
        }
    }
}

impl<N> MeasureValue<N> {
    fn read<T>(self, unit: impl Fn(N) -> T) -> Value<T> {
        match self {
            Self::Known { value, evidence } => Value::Known {
                value: unit(value),
                evidence: evidence.map(Evidence::from),
            },
            Self::Unknown => Value::Unknown,
            Self::Inapplicable => Value::Inapplicable,
        }
    }
}

impl From<&Evidence> for EvidenceValue {
    fn from(evidence: &Evidence) -> Self {
        Self {
            source: evidence.source.as_str().into(),
            checked: evidence.checked.as_str().into(),
            status: match evidence.status {
                EvidenceStatus::Provisional => EvidenceStatusValue::Provisional,
                EvidenceStatus::Confirmed => EvidenceStatusValue::Confirmed,
            },
        }
    }
}

impl From<EvidenceValue> for Evidence {
    fn from(value: EvidenceValue) -> Self {
        Self {
            source: value.source.0,
            checked: value.checked.0,
            status: match value.status {
                EvidenceStatusValue::Provisional => EvidenceStatus::Provisional,
                EvidenceStatusValue::Confirmed => EvidenceStatus::Confirmed,
            },
        }
    }
}
