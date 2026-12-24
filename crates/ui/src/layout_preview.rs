// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window learns about a layout of another program (R-IO-2, R-IO-17).

use spwk_layout_import::api::LayoutImport;

/// A layout that was read and is not open yet.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutPreview {
    /// The name of its file without the extension, which becomes that of the Project.
    pub name: String,
    /// The Project that it would become, with everything that the user has to know.
    pub import: LayoutImport,
}
