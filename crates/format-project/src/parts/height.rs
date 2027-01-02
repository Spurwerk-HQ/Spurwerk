// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The heights and the bed of the pieces of the part `track`.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::EndpointIndex;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::Millimetres;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Cover;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;

/// The height of an endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct HeightValue {
    /// The place of the endpoint in the list of the geometry, from 0.
    endpoint: u32,
    /// The height of the track above the zero level of the plan, at most 10 m above or below it.
    height_mm: Millimetres,
}

/// What a piece lies on and what covers it. What is not given is as usual.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct BedValue {
    /// Whether the piece is hidden, as in a tunnel.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    hidden: bool,
    /// What it lies on; without it, the ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    support: Option<SupportValue>,
    /// Whether its sleepers are covered, as in a street.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    sleepers_covered: bool,
}

/// What a piece lies on other than the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum SupportValue {
    Roadbed,
    Bridge,
}

impl From<(&EndpointIndex, &Length)> for HeightValue {
    fn from((end, height): (&EndpointIndex, &Length)) -> Self {
        Self {
            // No article has so many endpoints that the number would not fit.
            endpoint: u32::try_from(end.0).unwrap_or(u32::MAX),
            height_mm: (*height).into(),
        }
    }
}

/// The heights by their endpoints, each of which has one at most.
pub(crate) fn heights(
    values: Vec<HeightValue>,
) -> Result<BTreeMap<EndpointIndex, Length>, Invalid> {
    let mut heights = BTreeMap::new();
    for value in values {
        let end = EndpointIndex(usize::try_from(value.endpoint).or(Err(Invalid))?);
        if heights.insert(end, value.height_mm.length()).is_some() {
            return Err(Invalid);
        }
    }
    Ok(heights)
}

impl BedValue {
    /// The value of a bed that is not as usual.
    pub(crate) fn unusual(bed: TrackBed) -> Option<Self> {
        (bed != TrackBed::default()).then(|| bed.into())
    }
}

impl From<TrackBed> for BedValue {
    fn from(bed: TrackBed) -> Self {
        Self {
            hidden: match bed.cover {
                Cover::Open => false,
                Cover::Hidden => true,
            },
            support: match bed.support {
                Support::Ground => None,
                Support::Roadbed => Some(SupportValue::Roadbed),
                Support::Bridge => Some(SupportValue::Bridge),
            },
            sleepers_covered: match bed.sleepers {
                Sleepers::Visible => false,
                Sleepers::Covered => true,
            },
        }
    }
}

impl From<BedValue> for TrackBed {
    fn from(bed: BedValue) -> Self {
        Self {
            cover: if bed.hidden {
                Cover::Hidden
            } else {
                Cover::Open
            },
            support: match bed.support {
                None => Support::Ground,
                Some(SupportValue::Roadbed) => Support::Roadbed,
                Some(SupportValue::Bridge) => Support::Bridge,
            },
            sleepers: if bed.sleepers_covered {
                Sleepers::Covered
            } else {
                Sleepers::Visible
            },
        }
    }
}
