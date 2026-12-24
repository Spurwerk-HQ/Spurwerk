// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules of the port for documents.

use spwk_document::api::DataFile;
use spwk_document::api::Document;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_interchange::api::DataPolicy;
use spwk_ports_interchange::api::DocumentExporter;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::FindingPolicy;
use spwk_shared_kernel::api::MessageId;

use crate::contract::Violation;
use crate::contract::expect;
use crate::exporter_contract::check_extension;

/// Checks the rules of the port with complete `documents` that the format can hold.
///
/// # Errors
///
/// Returns the first rule that the exporter breaks.
pub fn check_document_exporter(
    exporter: &dyn DocumentExporter,
    documents: &[Document],
) -> Result<(), Violation> {
    let descriptor = exporter.descriptor();
    expect(
        "an exporter says that it is one",
        &descriptor.component.extension_point,
        &ExtensionPoint::Exporter,
    )?;
    check_extension(descriptor.file)?;
    for document in documents {
        let file = exporter.export(document);
        let is_written = file.as_ref().is_ok_and(|content| !content.is_empty());
        expect("every document is written", &is_written, &true)?;
        expect(
            "the same document gives the same file",
            &exporter.export(document),
            &file,
        )?;
        let mut untitled = document.clone();
        untitled.title.clear();
        let is_refused = matches!(
            exporter.export(&untitled),
            Err(ExportError::OpenFindings(findings)) if findings == untitled.check()
        );
        expect(
            "open findings are refused where the exporter says so",
            &is_refused,
            &(descriptor.findings == FindingPolicy::Refuse),
        )?;
        let mut with_data = document.clone();
        with_data.data = Some(DataFile {
            name: "Data.csv".to_owned(),
            media_type: "text/csv",
            description: MessageId::new("dialog-close"),
            content: b"one".to_vec(),
        });
        let with_data = exporter.export(&with_data);
        expect(
            "data of a document are never dropped",
            &(with_data == file),
            &false,
        )?;
        expect(
            "a document with data is written where the exporter says so",
            &with_data.is_ok(),
            &(descriptor.data == DataPolicy::Embed),
        )?;
    }
    Ok(())
}
