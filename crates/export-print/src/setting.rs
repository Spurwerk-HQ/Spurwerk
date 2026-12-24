// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sets a document in its own language.

use spwk_document::api::Document;
use spwk_document_layout::api::Layout;
use spwk_document_layout::api::lay_out;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::ExportError;

/// Sets `document` in the language that it names, or in the source language if it names none.
pub(crate) fn set(document: &Document, languages: &Languages) -> Result<Layout, ExportError> {
    let language = document.language.as_deref();
    let language = language.unwrap_or(spwk_l10n::api::SOURCE_LANGUAGE);
    let translator = Translator::new(languages, language)
        .map_err(|error| ExportError::NotRepresentable(error.to_string()))?;
    lay_out(document, &translator).map_err(|error| ExportError::NotRepresentable(error.to_string()))
}
