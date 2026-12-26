// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window learns about a layout of another program (R-IO-2, R-IO-17).

use std::sync::Arc;

use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;

use crate::vehicle_preview::VehiclePreview;

/// A layout that was read and is not open yet.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutPreview {
    /// The name of its file without the extension, which becomes that of the Project.
    pub name: String,
    /// The Project that it would become, with everything that the user has to know.
    pub import: LayoutImport,
    /// The same with the articles that the importer suggests, if it suggests any.
    pub confirmed: Option<LayoutImport>,
    /// The vehicles in the file, if it holds any.
    pub vehicles: Option<Arc<VehiclePreview>>,
}

impl LayoutPreview {
    /// The Project that the layout becomes with or without the suggested articles.
    #[must_use]
    pub fn chosen(&self, suggestions: Suggestions) -> &LayoutImport {
        match (suggestions, &self.confirmed) {
            (Suggestions::Confirmed, Some(confirmed)) => confirmed,
            _ => &self.import,
        }
    }
}
