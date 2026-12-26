// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lengths as people write them, in metric units and in inches.

use std::borrow::Cow;

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;

use crate::translator::Translator;
use crate::value::Number;

/// No measure that a person types is longer.
const LONGEST_INPUT: usize = 64;
/// The finest part of an inch on a common ruler.
const PARTS_PER_INCH: u32 = 64;
const INCHES_PER_FOOT: f64 = 12.0;
const MILLIMETRES_PER_CENTIMETRE: f64 = 10.0;

const fn symbol(unit: LengthUnit) -> MessageId {
    match unit {
        LengthUnit::Millimetres => MessageId::new("unit-millimetre"),
        LengthUnit::Centimetres => MessageId::new("unit-centimetre"),
        LengthUnit::Inches | LengthUnit::InchFractions => MessageId::new("unit-inch"),
    }
}

/// A unit that a person may type behind a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TypedUnit {
    Millimetre,
    Centimetre,
    Metre,
    Inch,
    Foot,
}

impl From<LengthUnit> for TypedUnit {
    fn from(unit: LengthUnit) -> Self {
        match unit {
            LengthUnit::Millimetres => Self::Millimetre,
            LengthUnit::Centimetres => Self::Centimetre,
            LengthUnit::Inches | LengthUnit::InchFractions => Self::Inch,
        }
    }
}

impl TypedUnit {
    fn of(name: &str) -> Option<Self> {
        let unit = match name.to_lowercase().as_str() {
            "mm" => Self::Millimetre,
            "cm" => Self::Centimetre,
            "m" => Self::Metre,
            "in" | "inch" | "inches" | "\"" | "\u{2033}" | "''" => Self::Inch,
            "ft" | "foot" | "feet" | "'" | "\u{2032}" => Self::Foot,
            _ => return None,
        };
        Some(unit)
    }

    fn length(self, value: f64) -> Length {
        match self {
            Self::Millimetre => Length::from_millimetres(value),
            Self::Centimetre => Length::from_millimetres(value * MILLIMETRES_PER_CENTIMETRE),
            Self::Metre => Length::from_millimetres(value * 1000.0),
            Self::Inch => Length::from_inches(value),
            Self::Foot => Length::from_inches(value * INCHES_PER_FOOT),
        }
    }
}

impl Translator {
    /// The symbol of `unit`.
    #[must_use]
    pub fn length_symbol(&self, unit: LengthUnit) -> Cow<'_, str> {
        self.text(symbol(unit))
    }

    /// Writes `length` in `unit` with its symbol, for use inside a sentence.
    #[must_use]
    pub fn length_with_unit(&self, length: Length, unit: LengthUnit) -> String {
        format!(
            "{}\u{a0}{}",
            self.length(length, unit),
            self.length_symbol(unit)
        )
    }

    /// Writes `length` in `unit` without its symbol.
    #[must_use]
    pub fn length(&self, length: Length, unit: LengthUnit) -> String {
        let number = |value, decimals| {
            let number = Number { value, decimals };
            self.conventions().format_shortest(number)
        };
        match unit {
            LengthUnit::Millimetres => number(length.millimetres(), 2),
            LengthUnit::Centimetres => number(length.millimetres() / MILLIMETRES_PER_CENTIMETRE, 3),
            LengthUnit::Inches => number(length.inches(), 3),
            LengthUnit::InchFractions => {
                let parts = (length.inches() * f64::from(PARTS_PER_INCH)).round();
                let whole = (parts / f64::from(PARTS_PER_INCH)).trunc();
                let rest = (parts - whole * f64::from(PARTS_PER_INCH)).abs();
                let Some((above, below)) = reduced(rest) else {
                    return number(whole, 0);
                };
                if whole.abs() > 0.0 {
                    format!("{} {above}/{below}", number(whole, 0))
                } else {
                    let sign = if parts < 0.0 { "-" } else { "" };
                    format!("{sign}{above}/{below}")
                }
            }
        }
    }

    /// Reads a length that a person typed: a number or a fraction, in `unit` unless another one
    /// follows it, such as "25.4 mm", "3/4 in" or `1' 2 1/2"`.
    #[must_use]
    pub fn read_length(&self, typed: &str, unit: LengthUnit) -> Option<Length> {
        let typed = typed.trim();
        if typed.len() > LONGEST_INPUT {
            return None;
        }
        let (sign, digits) = match typed.strip_prefix(['-', '\u{2212}']) {
            Some(digits) => (-1.0, digits),
            None => (1.0, typed),
        };
        let (value, name, rest) = self.read_part(digits)?;
        let own = self.length_symbol(unit);
        let unit_of = |name: &str, default| {
            if name.is_empty() {
                Some(default)
            } else if name == own {
                Some(TypedUnit::from(unit))
            } else {
                TypedUnit::of(name)
            }
        };
        let first = unit_of(name, TypedUnit::from(unit))?;
        let mut length = first.length(value);
        if !rest.is_empty() {
            let (value, name, rest) = self.read_part(rest)?;
            let second = unit_of(name, TypedUnit::Inch)?;
            if (first, second, rest) != (TypedUnit::Foot, TypedUnit::Inch, "") {
                return None;
            }
            length = length + second.length(value);
        }
        length.is_finite().then_some(length * sign)
    }

    /// Reads a number without a sign and the unit behind it, and returns what is left.
    fn read_part<'a>(&self, text: &'a str) -> Option<(f64, &'a str, &'a str)> {
        let is_number = |one: char| {
            one.is_ascii_digit()
                || matches!(one, '.' | ',')
                || self.conventions().group_separator.contains(one) && !one.is_ascii_whitespace()
        };
        let (number, rest) = split_after(text.trim_start(), is_number);
        let (value, rest) = if let Some(rest) = rest.strip_prefix('/') {
            let (below, rest) = split_after(rest, |one| one.is_ascii_digit());
            (fraction(number, below)?, rest)
        } else {
            let whole = self.conventions().read_number(number)?;
            match mixed_fraction(rest) {
                Some((value, rest)) => (whole + value?, rest),
                None => (whole, rest),
            }
        };
        let (name, rest) = split_after(rest.trim_start(), |one| {
            !one.is_ascii_digit() && !one.is_whitespace()
        });
        Some((value, name, rest.trim_start()))
    }
}

/// The fraction behind a whole number, as in "1 3/4" or "1-3/4", and what follows it.
fn mixed_fraction(text: &str) -> Option<(Option<f64>, &str)> {
    let text = text.strip_prefix('-').unwrap_or(text).trim_start();
    let (above, rest) = split_after(text, |one| one.is_ascii_digit());
    let rest = rest.strip_prefix('/')?;
    let (below, rest) = split_after(rest, |one| one.is_ascii_digit());
    Some((fraction(above, below), rest))
}

fn fraction(above: &str, below: &str) -> Option<f64> {
    let above: u32 = above.parse().ok()?;
    let below: u32 = below.parse().ok()?;
    (below > 0).then(|| f64::from(above) / f64::from(below))
}

/// Splits `text` behind the characters at its start that `belongs` accepts.
fn split_after(text: &str, belongs: impl Fn(char) -> bool) -> (&str, &str) {
    let end = text.find(|one| !belongs(one)).unwrap_or(text.len());
    text.split_at(end)
}

/// `parts` of [`PARTS_PER_INCH`] as the shortest fraction, or `None` for no part.
fn reduced(parts: f64) -> Option<(f64, u32)> {
    let mut above = parts;
    let mut below = PARTS_PER_INCH;
    if above <= 0.0 {
        return None;
    }
    while (above / 2.0).fract() <= 0.0 {
        above /= 2.0;
        below /= 2;
    }
    Some((above, below))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::languages::Languages;

    fn translator(tag: &str) -> Translator {
        Translator::new(&Languages::bundled().unwrap(), tag).unwrap()
    }

    #[test]
    fn reads_every_way_to_write_a_length() {
        let cases = [
            ("1 in", LengthUnit::Millimetres, 25.4),
            ("25,4 mm", LengthUnit::Inches, 25.4),
            ("25.4", LengthUnit::Millimetres, 25.4),
            ("3/4 in", LengthUnit::Millimetres, 19.05),
            ("3/4\"", LengthUnit::Millimetres, 19.05),
            ("23.1", LengthUnit::Centimetres, 231.0),
            ("231 mm", LengthUnit::Centimetres, 231.0),
            ("1 1/2", LengthUnit::InchFractions, 38.1),
            ("1-1/2 inches", LengthUnit::Millimetres, 38.1),
            ("1' 2 1/2\"", LengthUnit::Millimetres, 368.3),
            ("1' 2", LengthUnit::Millimetres, 355.6),
            ("2 ft", LengthUnit::Millimetres, 609.6),
            ("-2 cm", LengthUnit::Inches, -20.0),
            ("\u{2212}1/4", LengthUnit::Inches, -6.35),
            ("1,234.5", LengthUnit::Millimetres, 1234.5),
            ("1.5 m", LengthUnit::Millimetres, 1500.0),
        ];
        for (typed, unit, expected) in cases {
            let length = translator("en-GB").read_length(typed, unit).unwrap();
            assert!(
                (length.millimetres() - expected).abs() < 1e-9,
                "{typed}: {length:?}"
            );
        }
    }

    #[test]
    fn refuses_what_is_no_length() {
        for typed in [
            "",
            "-",
            "mm",
            "1/0",
            "1 2",
            "1 mm 2 mm",
            "2 in 1 ft",
            "1 kg",
            "1/",
            "/2",
            "1 2/",
            "--1",
            "1' 2\" 3",
            "nan",
        ] {
            let length = translator("en-GB").read_length(typed, LengthUnit::Millimetres);
            assert_eq!(length, None, "{typed}");
        }
        let endless = "1".repeat(LONGEST_INPUT + 1);
        let length = translator("en-GB").read_length(&endless, LengthUnit::Millimetres);
        assert_eq!(length, None);
    }

    #[test]
    fn writes_lengths_as_the_user_reads_them() {
        let cases = [
            (25.4, LengthUnit::Millimetres, "25,4"),
            (25.4, LengthUnit::Inches, "1"),
            (231.25, LengthUnit::Centimetres, "23,125"),
            (38.1, LengthUnit::InchFractions, "1 1/2"),
            (-9.525, LengthUnit::InchFractions, "-3/8"),
            (0.0, LengthUnit::InchFractions, "0"),
            (25_400.4, LengthUnit::InchFractions, "1.000 1/64"),
            (1.0 / 3.0, LengthUnit::Millimetres, "0,33"),
        ];
        for (millimetres, unit, expected) in cases {
            let length = Length::from_millimetres(millimetres);
            assert_eq!(translator("de-DE").length(length, unit), expected);
        }
    }

    proptest! {
        #[test]
        fn any_input_is_read_or_refused(typed in ".*") {
            for unit in [LengthUnit::Millimetres, LengthUnit::InchFractions] {
                if let Some(length) = translator("de-DE").read_length(&typed, unit) {
                    prop_assert!(length.is_finite());
                }
            }
        }

        #[test]
        fn what_is_written_is_read_again(millimetres in -1e6..1e6) {
            let length = Length::from_millimetres(millimetres);
            for tag in ["en-GB", "de-DE"] {
                let translator = translator(tag);
                for (unit, error) in [
                    (LengthUnit::Millimetres, 0.006),
                    (LengthUnit::Inches, 0.013),
                    (LengthUnit::InchFractions, 0.2),
                ] {
                    let written = translator.length(length, unit);
                    let read = translator.read_length(&written, unit).unwrap();
                    prop_assert!((read - length).abs().millimetres() <= error, "{}", written);
                }
            }
        }
    }
}
