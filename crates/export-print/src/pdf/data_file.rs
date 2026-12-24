// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A file for programs inside the PDF, associated with the whole document.

use pdf_writer::Filter;
use pdf_writer::Finish as _;
use pdf_writer::Name;
use pdf_writer::Pdf;
use pdf_writer::Ref;
use pdf_writer::Str;
use pdf_writer::TextStr;
use pdf_writer::types::AssociationKind;
use spwk_document::api::DataFile;
use spwk_document::api::Date;

use super::PdfError;
use super::compressed;

/// A file that the catalogue has to name.
#[derive(Clone, Copy, Debug)]
pub(super) struct Embedded<'a> {
    pub(super) name: &'a str,
    pub(super) specification: Ref,
}

/// Writes `file` with its `description`.
pub(super) fn write<'a>(
    pdf: &mut Pdf,
    next: &mut Ref,
    file: &'a DataFile,
    description: &str,
    date: Option<Date>,
) -> Result<Embedded<'a>, PdfError> {
    let (content, specification) = (next.bump(), next.bump());
    let size = i32::try_from(file.content.len()).map_err(|_too_long| PdfError::TooLarge)?;
    let compressed = compressed(&file.content)?;
    let mut stream = pdf.embedded_file(content, &compressed);
    stream
        .subtype(Name(file.media_type.as_bytes()))
        .filter(Filter::FlateDecode);
    let mut parameters = stream.params();
    parameters.size(size);
    if let Some(date) = date {
        parameters.modification_date(
            pdf_writer::Date::new(date.year)
                .month(date.month)
                .day(date.day),
        );
    }
    parameters.finish();
    stream.finish();
    pdf.file_spec(specification)
        .path(Str(file.name.as_bytes()))
        .unic_file(TextStr(&file.name))
        .description(TextStr(description))
        .association_kind(AssociationKind::Data)
        .embedded_file_with_unicode(content);
    Ok(Embedded {
        name: &file.name,
        specification,
    })
}
