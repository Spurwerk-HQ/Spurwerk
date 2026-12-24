// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::catalogue_importer::CatalogueImporter;
pub use crate::catalogue_importer::CatalogueImporterDescriptor;
pub use crate::catalogue_importer::ImportError;
pub use crate::catalogue_importer::ImportedArticles;
pub use crate::catalogue_importer::SkipReason;
pub use crate::catalogue_importer::SkippedEntry;
pub use crate::document_exporter::DataPolicy;
pub use crate::document_exporter::DocumentExporter;
pub use crate::document_exporter::DocumentExporterDescriptor;
pub use crate::document_exporter::FindingPolicy;
pub use crate::document_exporter::Graphics;
pub use crate::document_exporter::PageCount;
pub use crate::exporter::ExportError;
pub use crate::exporter::ExportSource;
pub use crate::exporter::ExportedContent;
pub use crate::exporter::Exporter;
pub use crate::exporter::ExporterDescriptor;
pub use crate::exporter::FileType;
