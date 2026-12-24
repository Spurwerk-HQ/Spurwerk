// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::RecordError;
use crate::text::Fields;

use super::shape::InchPoint;

const ELEVATION_MODE_MASK: u32 = 0b111;

/// What an endpoint says about its height.
#[derive(Clone, Debug, PartialEq)]
pub enum Elevation {
    /// Nothing.
    None,
    /// A height the user set, in inches.
    Defined(f64),
    /// A height or grade the program derives, or one the user excluded.
    Derived,
    /// The name of a station.
    Station(String),
}

/// One end of a track object.
#[derive(Clone, Debug, PartialEq)]
pub struct Endpoint {
    /// The index of the object joined here.
    pub joined_to: Option<u32>,
    /// Where the end lies.
    pub position: InchPoint,
    /// The direction in which a train leaves the object here.
    pub direction_deg: f64,
    /// The height.
    pub elevation: Elevation,
}

impl Endpoint {
    /// Reads the fields after the keyword of a `T` (joined) or `E` (open) record.
    pub(crate) fn read(keyword: &str, fields: &mut Fields) -> Result<Self, RecordError> {
        let joined_to =
            if keyword.starts_with('T') { Some(fields.index("joined object")?) } else { None };
        Ok(Self {
            joined_to,
            position: InchPoint::read(fields)?,
            direction_deg: fields.number("angle")?,
            elevation: elevation(fields)?,
        })
    }
}

/// Reads `mode label-x label-y value`, the start of the optional elevation fields.
fn elevation(fields: &mut Fields) -> Result<Elevation, RecordError> {
    if fields.remaining() == 0 {
        return Ok(Elevation::None);
    }
    let mode = fields.index("elevation mode")? & ELEVATION_MODE_MASK;
    fields.skip(2);
    Ok(match mode {
        0 => Elevation::None,
        1 => Elevation::Defined(fields.number("height")?),
        5 => Elevation::Station(fields.text("station")?),
        _ => Elevation::Derived,
    })
}
