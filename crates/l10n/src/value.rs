// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The values that a message can take in.

use fluent_bundle::FluentArgs;
use fluent_bundle::FluentValue;
use fluent_bundle::types::FluentNumber;
use fluent_bundle::types::FluentNumberOptions;
use spwk_shared_kernel::api::plain_line;

use crate::convention::Conventions;

/// A number with a fixed count of decimals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Number {
    /// The value, which is rounded only for display.
    pub value: f64,
    /// How many digits stand after the decimal separator.
    pub decimals: usize,
}

impl Number {
    /// A count of things.
    #[must_use]
    pub fn whole(count: usize) -> Self {
        Self {
            value: u32::try_from(count).map_or(f64::from(u32::MAX), f64::from),
            decimals: 0,
        }
    }
}

/// A day of the Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// The year.
    pub year: u16,
    /// The month, from 1.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
}

/// The values of a message's variables by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arguments<'a>(Vec<(&'static str, Argument<'a>)>);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Argument<'a> {
    Text(&'a str),
    Number(Number),
    Date(Date),
}

impl<'a> Arguments<'a> {
    /// No values yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a text, such as a name the user chose. It is shown as one line that disguises nothing.
    #[must_use]
    pub fn text(self, name: &'static str, text: &'a str) -> Self {
        self.with(name, Argument::Text(text))
    }

    /// Adds a number, which also selects a plural form.
    #[must_use]
    pub fn number(self, name: &'static str, number: Number) -> Self {
        self.with(name, Argument::Number(number))
    }

    /// Adds a date.
    #[must_use]
    pub fn date(self, name: &'static str, date: Date) -> Self {
        self.with(name, Argument::Date(date))
    }

    fn with(mut self, name: &'static str, argument: Argument<'a>) -> Self {
        self.0.push((name, argument));
        self
    }

    pub(crate) fn to_fluent(&self, conventions: &Conventions) -> FluentArgs<'a> {
        let mut fluent = FluentArgs::with_capacity(self.0.len());
        for (name, argument) in &self.0 {
            let value = match *argument {
                Argument::Text(text) => FluentValue::from(plain_line(text)),
                Argument::Number(number) => FluentValue::Number(fluent_number(number)),
                Argument::Date(date) => FluentValue::from(conventions.format_date(date)),
            };
            fluent.set(*name, value);
        }
        fluent
    }
}

fn fluent_number(number: Number) -> FluentNumber {
    // The options have to equal those of a number in a catalogue, or a variant such as `[0]` never
    // matches.
    let options = FluentNumberOptions {
        minimum_fraction_digits: (number.decimals > 0).then_some(number.decimals),
        ..FluentNumberOptions::default()
    };
    FluentNumber::new(number.value, options)
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn a_number_equals_the_same_number_in_a_catalogue() {
        for (number, text) in [
            (Number::whole(0), "0"),
            (Number::whole(12), "12"),
            (
                Number {
                    value: 1.5,
                    decimals: 2,
                },
                "1.50",
            ),
        ] {
            assert_eq!(FluentNumber::from_str(text), Ok(fluent_number(number)));
        }
    }
}
