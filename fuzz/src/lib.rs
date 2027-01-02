// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the fuzz targets share.

use spwk_catalogue::api::Catalogue;
use spwk_format_project::api::ProjectFile;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::LayoutImportError;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;

/// Checks that `file` is refused or becomes a Project that can be saved, unless it holds more than
/// one can.
///
/// # Panics
///
/// Panics if that is not so, or if a second reading tells something else.
pub fn check_layout_importer(importer: &impl LayoutImporter, file: &[u8]) {
    let Ok(layout) = importer.read(file) else {
        return;
    };
    assert_eq!(importer.read(file).as_ref(), Ok(&layout));
    for suggestions in [Suggestions::Unconfirmed, Suggestions::Confirmed] {
        let import = LayoutImport::new(&layout, &Catalogue::default(), suggestions);
        if matches!(import, Err(LayoutImportError::TooManyObjects)) {
            continue;
        }
        let import = import.expect("what an importer accepts makes a Project");
        let saved = ProjectFile::new("1.0.0").write(import.project());
        assert_ne!(saved, Err(WriteError::Unwritable));
    }
}
