// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user says about a document of any kind.

use spwk_document::api::Block;
use spwk_document::api::Date;
use spwk_document::api::Document;
use spwk_document::api::Edition;
use spwk_document::api::PageFormat;
use spwk_document::api::PixelDensity;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::Scale;

/// How a document is printed.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentRequest {
    /// The BCP 47 tag of the language in which it is set.
    pub language: String,
    /// The unit in which it names lengths.
    pub lengths: LengthUnit,
    /// The day that it names.
    pub date: Option<Date>,
    /// The paper.
    pub page: PageFormat,
}

impl DocumentRequest {
    pub(crate) fn document(
        &self,
        project: &Project,
        kind: Text,
        scale: Option<Scale>,
        blocks: Vec<Block>,
    ) -> Document {
        Document {
            sheet_title: None,
            title: project.settings().title().to_owned(),
            kind,
            language: Some(self.language.clone()),
            date: self.date,
            scale,
            lengths: self.lengths,
            page: self.page,
            edition: Edition::default(),
            density: PixelDensity::default(),
            blocks,
            data: None,
        }
    }
}
