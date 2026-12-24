// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lists for tests.

use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedRecord;
use spwk_ports_interchange::api::Separator;

/// The list with `lines`, whose fields end with semicolons.
pub(crate) fn list(lines: &[&str]) -> ImportedList {
    let records = lines.iter().zip(1..).map(|(fields, line)| ImportedRecord {
        line,
        fields: fields.split(';').map(str::to_owned).collect(),
    });
    ImportedList {
        separator: Separator::Semicolon,
        records: records.collect(),
        unreadable: Vec::new(),
    }
}
