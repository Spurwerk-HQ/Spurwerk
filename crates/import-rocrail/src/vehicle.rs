// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Locomotives and cars.

use std::collections::BTreeSet;

use spwk_ports_interchange::api::UnusedPart;
use spwk_rolling_stock::api::Dimensions;
use spwk_rolling_stock::api::VehicleData;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::plain_line;
use spwk_shared_kernel::api::plain_text;

use crate::element_reader::Element;

/// How a plan states the lengths of its models.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Measure {
    /// What a length of one stands for.
    unit: Length,
    /// Shorter lengths belong to no model.
    shortest: Length,
}

impl Measure {
    /// The measure of the plan with this root.
    pub(crate) fn of(plan: &Element<'_>) -> Self {
        const MILLIMETRE: Length = Length::from_millimetres(1.0);
        const CENTIMETRE: Length = Length::from_millimetres(10.0);
        // Shorter than any prototype, and the longest coach if its centimetres pass for millimetres.
        const SHORTEST_PROTOTYPE: Length = Length::from_millimetres(3000.0);
        // The scale of a plan that names none.
        const H0: f64 = 87.0;
        let counts_centimetres =
            plan.attribute("metrics").map(|metrics| number(&metrics)) == Some(1);
        let scale = plan.attribute("scale");
        let scale = scale.and_then(|scale| scale.trim().parse::<f64>().ok());
        let scale = scale.filter(|scale| scale.is_finite() && *scale >= 1.0);
        Self {
            unit: if counts_centimetres {
                CENTIMETRE
            } else {
                MILLIMETRE
            },
            shortest: SHORTEST_PROTOTYPE * scale.unwrap_or(H0).recip(),
        }
    }
}

/// A locomotive or a car as a plan describes it.
#[derive(Debug, Default)]
pub(crate) struct Description {
    pub(crate) data: VehicleData,
    /// A length that no model has, so that `data` has none.
    pub(crate) odd_length: Option<Length>,
    /// What else the plan tells of the vehicle.
    pub(crate) unused: BTreeSet<UnusedPart>,
}

impl Description {
    pub(crate) fn read(vehicle: &Element<'_>, measure: Measure) -> Self {
        let mut read = Self::default();
        for (name, value) in vehicle.attributes() {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            let data = &mut read.data;
            match name {
                "id" => data.name = one_line(value),
                "roadname" => data.railway_company = one_line(value),
                "number" => data.road_number = one_line(value),
                "catnr" => data.article_number = one_line(value),
                "desc" | "remark" => add_line(&mut data.note, value),
                "len" => read.take_length(number(value), measure),
                _ => read.unused.extend(unused(name, value)),
            }
        }
        read
    }

    fn take_length(&mut self, count: i32, measure: Measure) {
        if count == 0 {
            return;
        }
        let length = measure.unit * f64::from(count);
        if length < measure.shortest || length > Dimensions::LARGEST {
            self.odd_length = Some(length);
        } else {
            self.data.dimensions.length_over_couplings = Some(length);
        }
    }
}

/// The part to which an attribute belongs that Spurwerk has no place for, unless it says nothing.
fn unused(name: &str, value: &str) -> Option<UnusedPart> {
    const SPEEDS: [&str; 6] = ["V_", "KMH_", "Cal", "Vminkmh", "Vmidkmh", "Vmaxkmh"];
    if matches!(name, "addr" | "secaddr") {
        return (number(value) != 0).then_some(UnusedPart::Addresses);
    }
    if SPEEDS.iter().any(|speed| name.starts_with(speed)) {
        return (number(value) > 0).then_some(UnusedPart::Speeds);
    }
    match name {
        "image" | "image2" => Some(UnusedPart::Pictures),
        _ => Some(UnusedPart::VehicleData),
    }
}

/// `text` with single spaces in the place of line breaks and other gaps.
fn one_line(text: &str) -> String {
    let text = plain_line(text);
    let words: Vec<_> = text.split_whitespace().collect();
    words.join(" ")
}

fn add_line(note: &mut String, line: &str) {
    if !note.is_empty() {
        note.push('\n');
    }
    note.push_str(&plain_text(line));
}

/// The number with which `text` begins, or zero.
fn number(text: &str) -> i32 {
    let text = text.trim_start();
    let digits = text.strip_prefix('-').unwrap_or(text);
    let end = digits.find(|digit: char| !digit.is_ascii_digit());
    let sign = text.len() - digits.len();
    let number = text.get(..end.map_or(text.len(), |end| sign + end));
    number.and_then(|number| number.parse().ok()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_read_as_far_as_they_go() {
        let numbers = ["12", " -3", "12.5", "", "x", "7 cm", "99999999999"].map(number);
        assert_eq!(numbers, [12, -3, 12, 0, 0, 7, 0]);
    }

    #[test]
    fn names_stand_on_one_line() {
        assert_eq!(one_line("BR 01\n  Mus\u{202e}eum\t"), "BR 01 Museum");
    }
}
