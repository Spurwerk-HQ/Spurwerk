// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The measures of an article one by one.

use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::measures::Measures;
use crate::measures_check::MeasureField;
use crate::value::Evidence;
use crate::value::Value;

/// A measure without its field.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Measure<'a> {
    /// A length.
    Length(&'a Value<Length>),
    /// An angle.
    Angle(&'a Value<Angle>),
    /// A number of things.
    Count(&'a Value<u16>),
}

impl<'a> Measure<'a> {
    /// What the measure rests on, if it says so.
    #[must_use]
    pub const fn evidence(self) -> Option<&'a Evidence> {
        match self {
            Self::Length(value) => value.evidence(),
            Self::Angle(value) => value.evidence(),
            Self::Count(value) => value.evidence(),
        }
    }

    /// Whether a known measure says what it rests on.
    pub(crate) const fn is_evident(self) -> bool {
        match self {
            Self::Length(value) => value.is_evident(),
            Self::Angle(value) => value.is_evident(),
            Self::Count(value) => value.is_evident(),
        }
    }
}

impl Measures {
    /// Every measure that the kind has, in the order in which makers usually give them.
    #[must_use]
    pub fn list(&self) -> Vec<(MeasureField, Measure<'_>)> {
        let length = |field, value| (field, Measure::Length(value));
        let angle = |field, value| (field, Measure::Angle(value));
        match self {
            Self::Straight { length: value } | Self::Flex { length: value } => {
                vec![length(MeasureField::Length, value)]
            }
            Self::Curve {
                radius,
                angle: turn,
            } => vec![
                length(MeasureField::Radius, radius),
                angle(MeasureField::Angle, turn),
            ],
            Self::Turnout {
                length: whole,
                lead,
                radius,
                angle: turn,
                side: _,
            } => vec![
                length(MeasureField::Length, whole),
                length(MeasureField::Lead, lead),
                length(MeasureField::Radius, radius),
                angle(MeasureField::Angle, turn),
            ],
            Self::CurvedTurnout {
                inner_radius,
                inner_angle,
                lead,
                outer_radius,
                outer_angle,
                side: _,
            } => vec![
                length(MeasureField::InnerRadius, inner_radius),
                angle(MeasureField::InnerAngle, inner_angle),
                length(MeasureField::Lead, lead),
                length(MeasureField::OuterRadius, outer_radius),
                angle(MeasureField::OuterAngle, outer_angle),
            ],
            Self::Crossing {
                length: whole,
                crossing_length,
                angle: turn,
                side: _,
            } => vec![
                length(MeasureField::Length, whole),
                length(MeasureField::CrossingLength, crossing_length),
                angle(MeasureField::Angle, turn),
            ],
            Self::Slip {
                kind: _,
                length: whole,
                angle: turn,
                radius,
            } => vec![
                length(MeasureField::Length, whole),
                angle(MeasureField::Angle, turn),
                length(MeasureField::Radius, radius),
            ],
            Self::Turntable { diameter, division } => vec![
                length(MeasureField::Diameter, diameter),
                angle(MeasureField::Division, division),
            ],
            Self::TransferTable {
                length: whole,
                spacing,
                tracks,
            } => vec![
                length(MeasureField::Length, whole),
                length(MeasureField::Spacing, spacing),
                (MeasureField::Tracks, Measure::Count(tracks)),
            ],
            Self::Other => Vec::new(),
        }
    }
}
