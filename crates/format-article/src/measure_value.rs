// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One value of an article and what it rests on.

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Evidence;
use spwk_catalogue::api::EvidenceStatus;
use spwk_catalogue::api::Value;

use crate::values::Text;

/// A measure, or the statement that there is none.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "state", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum MeasureValue<N> {
    /// The measure is known.
    Known {
        /// The measure.
        value: N,
        /// How far the article may differ from it, if a source states that.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tolerance: Option<N>,
        /// What it rests on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evidence: Option<EvidenceValue>,
    },
    /// No source states it.
    Unknown,
    /// The article cannot have it.
    Inapplicable,
}

crate::deserialize_tagged! {
    MeasureValue<N> by state {
        value: N,
        tolerance: N,
        evidence: EvidenceValue,
    }
    Known { value; tolerance, evidence }
    Unknown {}
    Inapplicable {}
}

/// What a measure rests on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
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
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) enum EvidenceStatusValue {
    /// The value waits for its confirmation.
    Provisional,
    /// The value is confirmed.
    Confirmed,
}

impl<T: Clone + Into<N>, N> From<&Value<T>> for MeasureValue<N> {
    fn from(value: &Value<T>) -> Self {
        match value {
            Value::Known {
                value,
                tolerance,
                evidence,
            } => Self::Known {
                value: value.clone().into(),
                tolerance: tolerance.clone().map(T::into),
                evidence: evidence.as_ref().map(EvidenceValue::from),
            },
            Value::Unknown => Self::Unknown,
            Value::Inapplicable => Self::Inapplicable,
        }
    }
}

impl<N> MeasureValue<N> {
    pub(crate) fn read<T>(self, unit: impl Fn(N) -> T) -> Value<T> {
        match self {
            Self::Known {
                value,
                tolerance,
                evidence,
            } => Value::Known {
                value: unit(value),
                tolerance: tolerance.map(unit),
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
