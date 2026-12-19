// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The quantities table embedded as CSV, the associated file PDF/A-4f allows (ISO 19005-4 §6.9,
//! ISO 32000-2 §14.13).

use pdf_writer::types::AssociationKind;
use pdf_writer::writers::Catalog;
use pdf_writer::{Date, Name, Pdf, Ref, Str, TextStr};

use crate::sample;

/// The attachment's file name.
const FILE_NAME: &str = "quantities.csv";

/// Object numbers of the file specification and the embedded file stream.
pub struct Refs {
    file_spec: Ref,
    stream: Ref,
}

impl Refs {
    /// Takes two object numbers from `next`.
    pub fn new(next: &mut Ref) -> Self {
        Self { file_spec: next.bump(), stream: next.bump() }
    }
}

/// Lists the file in the catalog's `EmbeddedFiles` name tree and its `AF` array.
pub fn link_from_catalog(catalog: &mut Catalog<'_>, refs: &Refs) {
    catalog.names().embedded_files().names().insert(Str(FILE_NAME.as_bytes()), refs.file_spec);
    catalog.insert(Name(b"AF")).array().item(refs.file_spec);
}

/// Writes the file specification and the embedded file.
pub fn write(pdf: &mut Pdf, refs: &Refs) {
    let csv = sample::table_csv();
    let size = i32::try_from(csv.len()).unwrap_or(i32::MAX);
    let date = Date::new(2026).month(12).day(19).hour(12).minute(0).second(0).utc_offset_hour(0);

    let mut file = pdf.embedded_file(refs.stream, csv.as_bytes());
    file.subtype(Name(b"text/csv"));
    file.params().size(size).modification_date(date);
    drop(file);

    pdf.file_spec(refs.file_spec)
        .path(Str(FILE_NAME.as_bytes()))
        .unic_file(TextStr(FILE_NAME))
        .description(TextStr("The quantities table as CSV"))
        .association_kind(AssociationKind::Data)
        .embedded_file_with_unicode(refs.stream);
}
