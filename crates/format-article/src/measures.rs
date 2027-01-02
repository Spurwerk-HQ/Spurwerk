// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The measures of an article.

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::MeasuresError;
use spwk_catalogue::api::SlipKind;
use spwk_geometry::api::Side;

use crate::geometry::GeometryValue;
use crate::measure_value::MeasureValue;
use crate::values::Degrees;
use crate::values::Millimetres;

/// The measures of an article by its kind.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum MeasuresValue {
    /// A straight.
    Straight {
        /// The length along the centre line.
        length_mm: MeasureValue<Millimetres>,
    },
    /// A curve.
    Curve {
        /// The radius of the centre line.
        radius_mm: MeasureValue<Millimetres>,
        /// The turn from end to end.
        angle_deg: MeasureValue<Degrees>,
    },
    /// A turnout with a straight main track.
    Turnout {
        /// The length of the main track.
        length_mm: MeasureValue<Millimetres>,
        /// The way along the main track to the start of the curve.
        lead_mm: MeasureValue<Millimetres>,
        /// The radius of the diverging track.
        radius_mm: MeasureValue<Millimetres>,
        /// The turn of the diverging track.
        angle_deg: MeasureValue<Degrees>,
        /// The side to which the track diverges.
        side: SideValue,
    },
    /// A turnout whose tracks both curve to one side.
    CurvedTurnout {
        /// The radius of the inner track, which curves from the points on.
        inner_radius_mm: MeasureValue<Millimetres>,
        /// The turn of the inner track.
        inner_angle_deg: MeasureValue<Degrees>,
        /// The straight between the points and the curve of the outer track.
        lead_mm: MeasureValue<Millimetres>,
        /// The radius of the outer track.
        outer_radius_mm: MeasureValue<Millimetres>,
        /// The turn of the outer track.
        outer_angle_deg: MeasureValue<Degrees>,
        /// The side to which both tracks curve.
        side: SideValue,
    },
    /// Two straights that cross at their middles.
    Crossing {
        /// The length of the main track.
        length_mm: MeasureValue<Millimetres>,
        /// The length of the track that crosses it.
        crossing_length_mm: MeasureValue<Millimetres>,
        /// The angle between the tracks.
        angle_deg: MeasureValue<Degrees>,
        /// The side to which the crossing track runs.
        side: SideValue,
    },
    /// Two straights of one length that cross at their middles, with a curve on one side.
    SingleSlip {
        /// The length of each straight.
        length_mm: MeasureValue<Millimetres>,
        /// The angle between the straights.
        angle_deg: MeasureValue<Degrees>,
        /// The radius of the curve.
        radius_mm: MeasureValue<Millimetres>,
    },
    /// Two straights of one length that cross at their middles, with a curve on each side.
    DoubleSlip {
        /// The length of each straight.
        length_mm: MeasureValue<Millimetres>,
        /// The angle between the straights.
        angle_deg: MeasureValue<Degrees>,
        /// The radius of the curves.
        radius_mm: MeasureValue<Millimetres>,
    },
    /// A bridge that turns about its middle.
    Turntable {
        /// The distance between two exits that face each other.
        diameter_mm: MeasureValue<Millimetres>,
        /// The smallest angle between two exits.
        division_deg: MeasureValue<Degrees>,
    },
    /// A bridge that moves sideways between parallel tracks.
    TransferTable {
        /// The distance between two exits that face each other.
        length_mm: MeasureValue<Millimetres>,
        /// The distance between neighbouring tracks.
        spacing_mm: MeasureValue<Millimetres>,
        /// The number of tracks on each side.
        tracks: MeasureValue<u16>,
    },
    /// Track that is bent and cut on the layout.
    Flex {
        /// The length as sold.
        length_mm: MeasureValue<Millimetres>,
    },
    /// Any other track.
    Other,
}

crate::deserialize_tagged! {
    MeasuresValue by kind {
        length_mm: MeasureValue<Millimetres>,
        crossing_length_mm: MeasureValue<Millimetres>,
        diameter_mm: MeasureValue<Millimetres>,
        spacing_mm: MeasureValue<Millimetres>,
        lead_mm: MeasureValue<Millimetres>,
        radius_mm: MeasureValue<Millimetres>,
        inner_radius_mm: MeasureValue<Millimetres>,
        outer_radius_mm: MeasureValue<Millimetres>,
        angle_deg: MeasureValue<Degrees>,
        inner_angle_deg: MeasureValue<Degrees>,
        outer_angle_deg: MeasureValue<Degrees>,
        division_deg: MeasureValue<Degrees>,
        tracks: MeasureValue<u16>,
        side: SideValue,
    }
    Straight { length_mm }
    Curve { radius_mm, angle_deg }
    Turnout { length_mm, lead_mm, radius_mm, angle_deg, side }
    CurvedTurnout {
        inner_radius_mm, inner_angle_deg, lead_mm, outer_radius_mm, outer_angle_deg, side
    }
    Crossing { length_mm, crossing_length_mm, angle_deg, side }
    SingleSlip { length_mm, angle_deg, radius_mm }
    DoubleSlip { length_mm, angle_deg, radius_mm }
    Turntable { diameter_mm, division_deg }
    TransferTable { length_mm, spacing_mm, tracks }
    Flex { length_mm }
    Other {}
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) enum SideValue {
    /// To the left, seen from the first end.
    Left,
    /// To the right, seen from the first end.
    Right,
}

impl From<Side> for SideValue {
    fn from(side: Side) -> Self {
        match side {
            Side::Left => Self::Left,
            Side::Right => Self::Right,
        }
    }
}

impl From<SideValue> for Side {
    fn from(side: SideValue) -> Self {
        match side {
            SideValue::Left => Self::Left,
            SideValue::Right => Self::Right,
        }
    }
}

/// The geometry that the measures of an article fix, or why they fix none.
///
/// # Errors
///
/// Returns the error of `measures` when it holds none.
pub fn derived_geometry<'de, D: Deserializer<'de>>(
    measures: D,
) -> Result<Result<GeometryValue, MeasuresError>, D::Error> {
    let measures = Measures::from(MeasuresValue::deserialize(measures)?);
    let geometry = measures.geometry();
    Ok(geometry.map(|geometry| GeometryValue::from(&geometry)))
}

impl From<&Measures> for MeasuresValue {
    fn from(measures: &Measures) -> Self {
        match measures {
            Measures::Straight { length } => Self::Straight {
                length_mm: length.into(),
            },
            Measures::Curve { radius, angle } => Self::Curve {
                radius_mm: radius.into(),
                angle_deg: angle.into(),
            },
            Measures::Turnout {
                length,
                lead,
                radius,
                angle,
                side,
            } => Self::Turnout {
                length_mm: length.into(),
                lead_mm: lead.into(),
                radius_mm: radius.into(),
                angle_deg: angle.into(),
                side: (*side).into(),
            },
            Measures::CurvedTurnout {
                inner_radius,
                inner_angle,
                lead,
                outer_radius,
                outer_angle,
                side,
            } => Self::CurvedTurnout {
                inner_radius_mm: inner_radius.into(),
                inner_angle_deg: inner_angle.into(),
                lead_mm: lead.into(),
                outer_radius_mm: outer_radius.into(),
                outer_angle_deg: outer_angle.into(),
                side: (*side).into(),
            },
            Measures::Crossing {
                length,
                crossing_length,
                angle,
                side,
            } => Self::Crossing {
                length_mm: length.into(),
                crossing_length_mm: crossing_length.into(),
                angle_deg: angle.into(),
                side: (*side).into(),
            },
            Measures::Slip {
                kind,
                length,
                angle,
                radius,
            } => {
                let (length_mm, angle_deg) = (length.into(), angle.into());
                let radius_mm = radius.into();
                match kind {
                    SlipKind::Single => Self::SingleSlip {
                        length_mm,
                        angle_deg,
                        radius_mm,
                    },
                    SlipKind::Double => Self::DoubleSlip {
                        length_mm,
                        angle_deg,
                        radius_mm,
                    },
                }
            }
            Measures::Turntable { diameter, division } => Self::Turntable {
                diameter_mm: diameter.into(),
                division_deg: division.into(),
            },
            Measures::TransferTable {
                length,
                spacing,
                tracks,
            } => Self::TransferTable {
                length_mm: length.into(),
                spacing_mm: spacing.into(),
                tracks: tracks.into(),
            },
            Measures::Flex { length } => Self::Flex {
                length_mm: length.into(),
            },
            Measures::Other | _ => Self::Other,
        }
    }
}

impl From<MeasuresValue> for Measures {
    fn from(value: MeasuresValue) -> Self {
        match value {
            MeasuresValue::Straight { length_mm } => Self::Straight {
                length: length_mm.read(Millimetres::length),
            },
            MeasuresValue::Curve {
                radius_mm,
                angle_deg,
            } => Self::Curve {
                radius: radius_mm.read(Millimetres::length),
                angle: angle_deg.read(Degrees::angle),
            },
            MeasuresValue::Turnout {
                length_mm,
                lead_mm,
                radius_mm,
                angle_deg,
                side,
            } => Self::Turnout {
                length: length_mm.read(Millimetres::length),
                lead: lead_mm.read(Millimetres::length),
                radius: radius_mm.read(Millimetres::length),
                angle: angle_deg.read(Degrees::angle),
                side: side.into(),
            },
            MeasuresValue::CurvedTurnout {
                inner_radius_mm,
                inner_angle_deg,
                lead_mm,
                outer_radius_mm,
                outer_angle_deg,
                side,
            } => Self::CurvedTurnout {
                inner_radius: inner_radius_mm.read(Millimetres::length),
                inner_angle: inner_angle_deg.read(Degrees::angle),
                lead: lead_mm.read(Millimetres::length),
                outer_radius: outer_radius_mm.read(Millimetres::length),
                outer_angle: outer_angle_deg.read(Degrees::angle),
                side: side.into(),
            },
            MeasuresValue::Crossing {
                length_mm,
                crossing_length_mm,
                angle_deg,
                side,
            } => Self::Crossing {
                length: length_mm.read(Millimetres::length),
                crossing_length: crossing_length_mm.read(Millimetres::length),
                angle: angle_deg.read(Degrees::angle),
                side: side.into(),
            },
            MeasuresValue::SingleSlip {
                length_mm,
                angle_deg,
                radius_mm,
            } => slip(SlipKind::Single, length_mm, angle_deg, radius_mm),
            MeasuresValue::DoubleSlip {
                length_mm,
                angle_deg,
                radius_mm,
            } => slip(SlipKind::Double, length_mm, angle_deg, radius_mm),
            MeasuresValue::Turntable {
                diameter_mm,
                division_deg,
            } => Self::Turntable {
                diameter: diameter_mm.read(Millimetres::length),
                division: division_deg.read(Degrees::angle),
            },
            MeasuresValue::TransferTable {
                length_mm,
                spacing_mm,
                tracks,
            } => Self::TransferTable {
                length: length_mm.read(Millimetres::length),
                spacing: spacing_mm.read(Millimetres::length),
                tracks: tracks.read(|count| count),
            },
            MeasuresValue::Flex { length_mm } => Self::Flex {
                length: length_mm.read(Millimetres::length),
            },
            MeasuresValue::Other => Self::Other,
        }
    }
}

fn slip(
    kind: SlipKind,
    length: MeasureValue<Millimetres>,
    angle: MeasureValue<Degrees>,
    radius: MeasureValue<Millimetres>,
) -> Measures {
    Measures::Slip {
        kind,
        length: length.read(Millimetres::length),
        angle: angle.read(Degrees::angle),
        radius: radius.read(Millimetres::length),
    }
}
