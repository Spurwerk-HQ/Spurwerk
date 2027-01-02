// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! CSV in the profile of ADR-0013 rule 11: RFC 4180 in UTF-8 without a byte order mark.

use std::collections::BTreeSet;

use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::is_formula;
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

/// A file with the texts in it that a spreadsheet program could compute.
#[derive(Debug)]
pub(crate) struct CsvFile {
    text: String,
    formulas: BTreeSet<String>,
}

impl CsvFile {
    /// A file that holds its header row alone.
    pub(crate) fn new<const COLUMNS: usize>(header: [&str; COLUMNS]) -> Self {
        let mut file = Self {
            text: String::new(),
            formulas: BTreeSet::new(),
        };
        file.add(header);
        file
    }

    /// Adds one record with `fields`.
    pub(crate) fn add<'a>(&mut self, fields: impl IntoIterator<Item = &'a str>) {
        for (index, field) in fields.into_iter().enumerate() {
            if index > 0 {
                self.text.push(',');
            }
            if field.contains([',', '"', '\r', '\n']) {
                self.text.push('"');
                self.text.push_str(&field.replace('"', "\"\""));
                self.text.push('"');
            } else {
                self.text.push_str(field);
            }
            if holds_formula(field) {
                self.formulas.insert(field.to_owned());
            }
        }
        self.text.push_str(LINE_END);
    }

    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.text.into_bytes()
    }

    pub(crate) fn into_formulas(self) -> BTreeSet<String> {
        self.formulas
    }
}

/// Whether a spreadsheet program may compute a part of `field`.
///
/// A program that expects another separator than the comma begins a new cell at a semicolon, a tab
/// or a line break within the field.
fn holds_formula(field: &str) -> bool {
    field.split([';', '\t', '\r', '\n']).any(is_formula)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_fields_that_need_it_are_quoted() {
        let mut file = CsvFile::new(["a b", "", "1.5"]);
        file.add(["a,b", "2\" long", "one\r\ntwo", "ä\n"]);
        let expected = "a b,,1.5\r\n\"a,b\",\"2\"\" long\",\"one\r\ntwo\",\"ä\n\"\r\n";
        assert_eq!(file.into_bytes(), expected.as_bytes());
    }

    #[test]
    fn formulas_are_written_as_they_are_and_named_once() {
        let mut file = CsvFile::new(["name", "number"]);
        file.add(["=1+1", "-5"]);
        file.add(["=1+1", "Track; 1=1"]);
        file.add(["Track;=2+2", "Track\n@SUM(1)"]);
        let text = "name,number\r\n=1+1,-5\r\n=1+1,Track; 1=1\r\nTrack;=2+2,\"Track\n@SUM(1)\"\r\n";
        assert_eq!(file.text, text);
        let found: Vec<_> = file.into_formulas().into_iter().collect();
        assert_eq!(found, ["=1+1", "Track\n@SUM(1)", "Track;=2+2"]);
    }
}
