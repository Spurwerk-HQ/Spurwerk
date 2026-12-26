// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the drawing objects of the part `track` stand for.

use serde::Deserialize;
use serde::Serialize;
use spwk_format_article::api::Millimetres;
use spwk_format_article::deserialize_tagged;
use spwk_track::api::Laid;
use spwk_track::api::Profile;
use spwk_track::api::Purpose;
use spwk_track::api::Timber;

/// What a drawing object stands for on the layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum PurposeValue {
    /// It only explains the plan.
    #[default]
    Sketch,
    /// An edge of the table: a line, a rectangle, an ellipse, a path or a group.
    TableEdge,
    /// A piece of benchwork along a line.
    Benchwork {
        /// Its timber, if it is known.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        timber: Option<TimberValue>,
    },
    /// The outline of a building or of another object beside the track, of the same shapes as a
    /// table edge.
    Building,
}

deserialize_tagged! {
    PurposeValue by kind {
        timber: TimberValue,
    }
    Sketch {}
    TableEdge {}
    Benchwork { ; timber }
    Building {}
}

/// The timber of a piece of benchwork.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TimberValue {
    /// The form of its cross-section.
    profile: ProfileValue,
    /// The nominal width and height of the cross-section, both above 0.
    size_mm: [Millimetres; 2],
    /// The side that it lies on.
    laid: LaidValue,
}

/// The form of a cross-section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum ProfileValue {
    /// A single board.
    Rectangular,
    /// Two boards in the form of an L.
    LGirder,
    /// Two boards in the form of a T.
    TGirder,
}

/// The side that a piece of timber lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum LaidValue {
    /// The narrow one.
    OnEdge,
    /// The wide one.
    Flat,
}

impl PurposeValue {
    pub(super) fn is_sketch(&self) -> bool {
        *self == Self::Sketch
    }
}

impl From<Purpose> for PurposeValue {
    fn from(purpose: Purpose) -> Self {
        match purpose {
            Purpose::Sketch => Self::Sketch,
            Purpose::TableEdge => Self::TableEdge,
            Purpose::Benchwork(timber) => Self::Benchwork {
                timber: timber.map(TimberValue::from),
            },
            Purpose::Building => Self::Building,
        }
    }
}

impl From<PurposeValue> for Purpose {
    fn from(purpose: PurposeValue) -> Self {
        match purpose {
            PurposeValue::Sketch => Self::Sketch,
            PurposeValue::TableEdge => Self::TableEdge,
            PurposeValue::Benchwork { timber } => Self::Benchwork(timber.map(Timber::from)),
            PurposeValue::Building => Self::Building,
        }
    }
}

impl From<Timber> for TimberValue {
    fn from(timber: Timber) -> Self {
        Self {
            profile: match timber.profile {
                Profile::Rectangular => ProfileValue::Rectangular,
                Profile::LGirder => ProfileValue::LGirder,
                Profile::TGirder => ProfileValue::TGirder,
            },
            size_mm: [timber.width, timber.height].map(Millimetres::from),
            laid: match timber.laid {
                Laid::OnEdge => LaidValue::OnEdge,
                Laid::Flat => LaidValue::Flat,
            },
        }
    }
}

impl From<TimberValue> for Timber {
    fn from(timber: TimberValue) -> Self {
        let [width, height] = timber.size_mm;
        Self {
            profile: match timber.profile {
                ProfileValue::Rectangular => Profile::Rectangular,
                ProfileValue::LGirder => Profile::LGirder,
                ProfileValue::TGirder => Profile::TGirder,
            },
            width: width.length(),
            height: height.length(),
            laid: match timber.laid {
                LaidValue::OnEdge => Laid::OnEdge,
                LaidValue::Flat => Laid::Flat,
            },
        }
    }
}
