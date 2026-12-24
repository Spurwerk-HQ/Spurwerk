// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::{RecordError, RecordProblem};
use crate::omission::{Omission, Omissions};
use crate::text::Fields;
use crate::vehicle::CalendarDate;

/// The fields that place a vehicle on the track: index, layer, x, y and angle.
const POSITION_FIELDS: usize = 5;

/// A vehicle model (`CARPART`, or the first part of a `CAR`), in inches on the layout.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleRecord {
    /// The manufacturer.
    pub manufacturer: String,
    /// The vehicle the model stands for.
    pub prototype: String,
    /// The description.
    pub description: String,
    /// The article number.
    pub part: String,
    /// The railway company.
    pub road: String,
    /// The short mark of the owner.
    pub reporting_mark: String,
    /// The number on the vehicle.
    pub number: String,
    /// The code of its kind.
    pub kind: u32,
    /// The length of the body.
    pub length: f64,
    /// The width of the body.
    pub width: f64,
    /// The distance of the bogie centres.
    pub bogie_distance: f64,
    /// The length over couplers.
    pub coupled_length: f64,
}

impl VehicleRecord {
    /// Reads `options type length width 0 0 bogie-distance coupled-length colour`.
    pub(super) fn read(
        title: &str,
        fields: &mut Fields,
        omitted: &mut Omissions,
    ) -> Result<Self, RecordError> {
        let mut parts = title.split('\t').map(|part| part.trim().to_owned());
        let mut next = || parts.next().unwrap_or_default();
        let options = fields.whole("options")?;
        let record = Self {
            manufacturer: next(),
            prototype: next(),
            description: next(),
            part: next(),
            road: next(),
            reporting_mark: next(),
            number: next(),
            kind: fields.index("vehicle type")?,
            length: fields.number("length")?,
            width: fields.number("width")?,
            bogie_distance: {
                fields.skip(2);
                fields.number("bogie distance")?
            },
            coupled_length: fields.number("coupled length")?,
        };
        let colour = fields.whole("colour")?;
        if options != 0 || colour != 0 {
            omitted.add(Omission::VehicleAppearance);
        }
        Ok(record)
    }
}

/// A vehicle of the car inventory (`CAR`).
#[derive(Clone, Debug, PartialEq)]
pub struct InventoryRecord {
    /// The name of the scale.
    pub scale: String,
    /// The model.
    pub model: VehicleRecord,
    /// What the user paid; 0 for no entry.
    pub purchase_price: f64,
    /// The present value; 0 for no entry.
    pub current_price: f64,
    /// The condition; 0 for no entry.
    pub condition: u32,
    /// When it was bought.
    pub purchase_date: Option<CalendarDate>,
    /// When it was last serviced.
    pub service_date: Option<CalendarDate>,
    /// The user's note, or an empty text.
    pub note: String,
}

impl InventoryRecord {
    /// Reads `index scale "title"`, the model, then `price value condition bought serviced`, six
    /// unused fields, from version 12 on the note, and the position of a vehicle on the track.
    ///
    /// Up to version 11 the note stands on lines of its own and comes as `prose`.
    pub(super) fn read(
        mut fields: Fields,
        prose: String,
        omitted: &mut Omissions,
    ) -> Result<Self, RecordError> {
        const UNUSED_FIELDS: usize = 6;
        let fields = &mut fields;
        fields.skip(1);
        let scale = fields.text("scale")?;
        let title = fields.text("title")?;
        let model = VehicleRecord::read(&title, fields, omitted)?;
        let mut record = Self {
            scale,
            model,
            purchase_price: fields.number("purchase price")?,
            current_price: fields.number("current price")?,
            condition: fields.index("condition")?,
            purchase_date: date(fields, "purchase date")?,
            service_date: date(fields, "service date")?,
            note: prose,
        };
        fields.skip(UNUSED_FIELDS);
        if !fields.remaining().is_multiple_of(POSITION_FIELDS) {
            record.note = fields.text("note")?;
        }
        if fields.remaining() > 0 {
            omitted.add(Omission::VehiclePosition);
        }
        Ok(record)
    }
}

/// Reads a date such as `20261224`; 0 is no date.
fn date(fields: &mut Fields, name: &'static str) -> Result<Option<CalendarDate>, RecordError> {
    let digits = fields.index(name)?;
    if digits == 0 {
        return Ok(None);
    }
    let year = u16::try_from(digits / 10_000).ok();
    let month = u8::try_from(digits / 100 % 100).ok().filter(|month| (1..=12).contains(month));
    let day = u8::try_from(digits % 100).ok().filter(|day| (1..=31).contains(day));
    match (year, month, day) {
        (Some(year), Some(month), Some(day)) => Ok(Some(CalendarDate { year, month, day })),
        _ => Err(fields.error(RecordProblem::Number(name))),
    }
}
