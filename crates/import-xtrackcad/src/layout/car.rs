// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The vehicles of a layout file.

use spwk_ports_interchange::api::ImportedVehicle;
use spwk_rolling_stock::api::Dimensions;
use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::VehicleData;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::plain_text;

use super::record::Record;
use crate::words::Words;

/// How many numbers follow the prices: the condition, the dates of purchase and of service, and six
/// that are not used.
const NUMBERS_BEHIND_PRICES: usize = 9;

/// The bit of the options that tells about a note.
const HAS_NOTE: u32 = 256;

/// A vehicle of the file.
#[derive(Debug)]
pub(super) struct CarRecord {
    pub(super) vehicle: ImportedVehicle,
    /// Whether the file also tells its price, its condition or when it was bought or serviced.
    pub(super) has_values: bool,
}

impl CarRecord {
    /// Reads a record with a vehicle; `None` if it is damaged or tells the vehicle from no other.
    pub(super) fn read(record: &Record<'_>) -> Option<Self> {
        let mut words = record.head;
        let (title, _options) = title_and_options(&mut words)?;
        let _kind = words.index()?;
        let [length, width] = words.numbers()?;
        let _place_of_the_body: [f64; 2] = words.numbers()?;
        let [bogie_distance, coupled_length] = words.numbers()?;
        let _colour = words.index()?;
        let has_values = take_values(&mut words);
        let mut data = named(&title);
        data.dimensions = Dimensions {
            length_over_buffers: size(length),
            length_over_couplings: size(coupled_length),
            width: size(width),
            bogie_distance: size(bogie_distance),
        };
        data.note = if words.is_at_text() {
            words.escaped_text()?
        } else {
            plain_text(&record.text.join("\n")).into_owned()
        };
        let vehicle = ImportedVehicle {
            line: record.line,
            vehicle: NewVehicle::new(data).ok()?,
        };
        Some(Self {
            vehicle,
            has_values,
        })
    }
}

/// Whether the note about the vehicle that begins with `head` stands in the lines behind it, as in old
/// files.
pub(super) fn has_note(mut head: Words<'_>) -> bool {
    title_and_options(&mut head).is_some_and(|(_, options)| options & HAS_NOTE != 0)
}

/// Reads `number scale "title" options`.
fn title_and_options(words: &mut Words<'_>) -> Option<(String, u32)> {
    let _number = words.index()?;
    let _scale = words.word()?;
    Some((words.escaped_text()?, words.index()?))
}

/// Reads up to the note; returns whether price, value, condition or a date is known.
fn take_values(words: &mut Words<'_>) -> bool {
    let prices: Option<[f64; 2]> = words.numbers();
    let mut is_known = prices.is_some_and(|prices| prices.into_iter().any(|price| price > 0.0));
    for _ in 0..NUMBERS_BEHIND_PRICES {
        is_known |= words.index().is_some_and(|number| number > 0);
    }
    is_known
}

/// What the fields between the tabs of a title say.
fn named(title: &str) -> VehicleData {
    let mut fields = title.split('\t').map(str::trim);
    let mut next = || fields.next().unwrap_or_default();
    let [manufacturer, prototype, description, article_number] = [next(), next(), next(), next()];
    let [railway_company, mark, number] = [next(), next(), next()];
    VehicleData {
        manufacturer: manufacturer.to_owned(),
        article_number: article_number.to_owned(),
        name: joined(prototype, description),
        railway_company: railway_company.to_owned(),
        road_number: joined(mark, number),
        ..VehicleData::default()
    }
}

/// Both texts, unless the second one says the first one too.
fn joined(first: &str, second: &str) -> String {
    if second.contains(first) {
        second.to_owned()
    } else {
        format!("{first} {second}").trim_end().to_owned()
    }
}

/// A size in inches, of which zero stands for an unknown one.
fn size(inches: f64) -> Option<Length> {
    (inches > 0.0).then(|| Length::from_inches(inches))
}
