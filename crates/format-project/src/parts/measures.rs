// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The measures of an article.

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Evidence;
use spwk_catalogue::api::EvidenceStatus;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Side;

use crate::parts::tagged::deserialize_tagged;
use crate::parts::values::Millimetres;
use crate::parts::values::Number;
use crate::parts::values::Text;
/// The measures of an article by its kind. Lengths are in millimetres, angles in radians.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum MeasuresValue {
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

deserialize_tagged! {
    MeasuresValue by kind {
        length: MeasureValue<Millimetres>,
        lead: MeasureValue<Millimetres>,
        radius: MeasureValue<Millimetres>,
        angle: MeasureValue<Number>,
        side: SideValue,
    }
    Straight { length }
    Curve { radius, angle }
    Turnout { length, lead, radius, angle, side }
    Flex { length }
    Other {}
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) enum SideValue {
    /// To the left, seen from the points.
    Left,
    /// To the right, seen from the points.
    Right,
}

/// A measure, or the statement that there is none.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "state", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum MeasureValue<N> {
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

deserialize_tagged! {
    MeasureValue<N> by state {
        value: N,
        evidence: EvidenceValue,
    }
    Known { value; evidence }
    Unknown {}
    Inapplicable {}
}

/// What a measure rests on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct EvidenceValue {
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
pub(crate) enum EvidenceStatusValue {
    /// The value waits for its confirmation.
    Provisional,
    /// The value is confirmed.
    Confirmed,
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
