// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! CSV in the profile of ADR-0013 rule 11: RFC 4180 in UTF-8 without a byte order mark.

const LINE_END: &str = "\r\n";

/// Adds one record with `fields` to `file`.
pub(crate) fn add_record<'a>(file: &mut String, fields: impl IntoIterator<Item = &'a str>) {
    for (index, field) in fields.into_iter().enumerate() {
        if index > 0 {
            file.push(',');
        }
        if field.contains([',', '"', '\r', '\n']) {
            file.push('"');
            file.push_str(&field.replace('"', "\"\""));
            file.push('"');
        } else {
            file.push_str(field);
        }
    }
    file.push_str(LINE_END);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_fields_that_need_it_are_quoted() {
        let mut file = String::new();
        add_record(&mut file, ["a b", "", "1.5"]);
        add_record(&mut file, ["a,b", "2\" long", "one\r\ntwo", "ä\n"]);
        let expected = "a b,,1.5\r\n\"a,b\",\"2\"\" long\",\"one\r\ntwo\",\"ä\n\"\r\n";
        assert_eq!(file, expected);
    }
}
