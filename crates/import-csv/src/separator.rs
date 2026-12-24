// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which separator a file uses.

use spwk_ports_interchange::api::Separator;

use crate::records::Records;

/// How many records are looked at.
const RECORDS_TRIED: usize = 20;
/// The first line by which Excel names the separator.
const DIRECTIVE: &str = "sep=";

/// The sign in the file.
pub(crate) const fn sign(separator: Separator) -> char {
    match separator {
        Separator::Semicolon => ';',
        Separator::Comma => ',',
        Separator::Tab => '\t',
    }
}

/// The separator that the first line names, with the rest of `text`.
pub(crate) fn directive(text: &str) -> Option<(Separator, &str)> {
    let rest = text.strip_prefix(DIRECTIVE)?;
    let mut all = Separator::ALL.into_iter();
    let (separator, rest) = all.find_map(|one| Some((one, rest.strip_prefix(sign(one))?)))?;
    let rest = rest.strip_prefix('\r').unwrap_or(rest);
    Some((separator, rest.strip_prefix('\n')?))
}

/// The separator with which even the shortest of the first records of `text` has the most fields.
/// A comma may also be a decimal sign, so that the others go first.
pub(crate) fn recognised(text: &str) -> Separator {
    let mut best = (Separator::Comma, 1);
    for separator in [Separator::Semicolon, Separator::Tab, Separator::Comma] {
        let records = Records::new(text, sign(separator), 1);
        let records = records.take(RECORDS_TRIED).filter_map(Result::ok);
        let shortest = records.map(|record| record.fields.len()).min();
        let shortest = shortest.unwrap_or_default();
        if shortest > best.1 {
            best = (separator, shortest);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_commas_are_no_separators() {
        for (text, separator) in [
            ("G1;2,50\nG2;3,75\n", Separator::Semicolon),
            ("G1,2.50\nG2,3.75\n", Separator::Comma),
            ("a\tb\nG1\t2,50\n", Separator::Tab),
            ("brand,number\n\"A; B; C\",G1\n", Separator::Comma),
            ("only one column\n", Separator::Comma),
        ] {
            assert_eq!(recognised(text), separator, "{text}");
        }
    }

    #[test]
    fn a_first_line_can_name_the_separator() {
        let named = directive("sep=;\r\na;b");
        assert_eq!(named, Some((Separator::Semicolon, "a;b")));
        assert_eq!(directive("sep=|\na|b"), None);
        assert_eq!(directive("a;b"), None);
    }
}
