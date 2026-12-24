// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! CSV in the profile of ADR-0013 rule 11: RFC 4180 in UTF-8 without a byte order mark.

use spwk_ports_interchange::api::FileType;
use spwk_shared_kernel::api::MessageId;

const LINE_END: &str = "\r\n";

/// The type of the files.
pub(crate) const FILE_TYPE: FileType = FileType {
    name: MessageId::new("file-type-csv"),
    extension: "csv",
    media_type: "text/csv",
};

/// A quantity as a field; empty where it is not known.
pub(crate) fn quantity(quantity: Option<usize>) -> String {
    quantity.map_or_else(String::new, |quantity| quantity.to_string())
}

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
