// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The look of the drawing objects of the part `track`.

use serde::Deserialize;
use serde::Serialize;
use spwk_format_article::api::Millimetres;
use spwk_format_article::deserialize_tagged;
use spwk_track::api::Colour;
use spwk_track::api::DrawingLook;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;

/// How a drawing object looks. What is not given is as usual.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LookValue {
    /// Its red, green and blue in sRGB; without it, it has the colour of its layer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    colour: Option<[u8; 3]>,
    /// The width of its lines; without it, they are as thin as usual.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    line_width: Option<WidthValue>,
    /// The pattern of its lines.
    #[serde(default, skip_serializing_if = "is_solid")]
    line_type: LineTypeValue,
    /// Whether the area within a closed line is filled.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    filled: bool,
}

/// The width of a line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(super) enum WidthValue {
    /// Heavier than usual at every zoom.
    Heavy,
    /// A width on the layout.
    Real {
        /// The width, above 0.
        width_mm: Millimetres,
    },
}

deserialize_tagged! {
    WidthValue by kind {
        width_mm: Millimetres,
    }
    Heavy {}
    Real { width_mm }
}

/// The pattern of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
enum LineTypeValue {
    #[default]
    Solid,
    Dashed,
    Dotted,
    DashDot,
    DashDotDot,
    /// A long and a short dash in turn.
    Centre,
    /// A long and two short dashes in turn.
    Phantom,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the value by reference"
)]
const fn is_solid(line: &LineTypeValue) -> bool {
    matches!(line, LineTypeValue::Solid)
}

impl LookValue {
    pub(super) fn is_usual(&self) -> bool {
        *self == Self::default()
    }
}

impl From<DrawingLook> for LookValue {
    fn from(look: DrawingLook) -> Self {
        Self {
            colour: look.colour.map(|Colour(colour)| colour),
            line_width: match look.width {
                LineWidth::Usual => None,
                LineWidth::Heavy => Some(WidthValue::Heavy),
                LineWidth::Real(width) => Some(WidthValue::Real {
                    width_mm: width.into(),
                }),
            },
            line_type: match look.line {
                LineType::Solid => LineTypeValue::Solid,
                LineType::Dashed => LineTypeValue::Dashed,
                LineType::Dotted => LineTypeValue::Dotted,
                LineType::DashDot => LineTypeValue::DashDot,
                LineType::DashDotDot => LineTypeValue::DashDotDot,
                LineType::Centre => LineTypeValue::Centre,
                LineType::Phantom => LineTypeValue::Phantom,
            },
            filled: look.is_filled,
        }
    }
}

impl From<LookValue> for DrawingLook {
    fn from(look: LookValue) -> Self {
        Self {
            colour: look.colour.map(Colour),
            width: match look.line_width {
                None => LineWidth::Usual,
                Some(WidthValue::Heavy) => LineWidth::Heavy,
                Some(WidthValue::Real { width_mm }) => LineWidth::Real(width_mm.length()),
            },
            line: match look.line_type {
                LineTypeValue::Solid => LineType::Solid,
                LineTypeValue::Dashed => LineType::Dashed,
                LineTypeValue::Dotted => LineType::Dotted,
                LineTypeValue::DashDot => LineType::DashDot,
                LineTypeValue::DashDotDot => LineType::DashDotDot,
                LineTypeValue::Centre => LineType::Centre,
                LineTypeValue::Phantom => LineType::Phantom,
            },
            is_filled: look.filled,
        }
    }
}
