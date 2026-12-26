// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sets a document in its own language.

use spwk_document::api::Document;
use spwk_document_layout::api::Layout;
use spwk_document_layout::api::lay_out_in_own_language;
use spwk_l10n::api::Languages;
use spwk_ports_interchange::api::ExportError;

/// The pages of `document`.
pub(crate) fn set(document: &Document, languages: &Languages) -> Result<Layout, ExportError> {
    lay_out_in_own_language(document, languages)
        .map_err(|error| ExportError::NotRepresentable(error.to_string()))
}
