// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What goes wrong with the files of the user.

use spwk_attachment::api::AttachmentError;
use spwk_layout_import::api::LayoutImportError;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_platform::api::FileError;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::WriteError;
use spwk_prices::api::TooManyPrices;
use spwk_store_autosave::api::AutosaveError;
use spwk_store_catalogue::api::CatalogueError;
use spwk_store_collection::api::CollectionProblem;
use spwk_store_collection::api::CollectionStoreError;
use spwk_store_prices::api::PriceStoreError;

use crate::log::event::Loggable;

/// Why a job was not done.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum FileProblem {
    /// The file service cannot reach the file.
    #[error(transparent)]
    File(#[from] FileError),
    /// The content is not opened.
    #[error(transparent)]
    Read(#[from] ReadError),
    /// The Project has no file.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The format cannot hold the Project.
    #[error(transparent)]
    Export(#[from] ExportError),
    /// The file is not imported.
    #[error(transparent)]
    Import(#[from] ImportError),
    /// The imported layout contradicts itself.
    #[error(transparent)]
    Layout(#[from] LayoutImportError),
    /// The file cannot belong to a note.
    #[error(transparent)]
    Attachment(#[from] AttachmentError),
    /// This build has no such exporter or importer.
    #[error("there is no component {0}")]
    NoComponent(&'static str),
    /// The Catalogue cannot hold an import.
    #[error(transparent)]
    Catalogue(CatalogueError),
    /// The user would have too many prices.
    #[error(transparent)]
    TooManyPrices(#[from] TooManyPrices),
    /// The prices cannot be kept.
    #[error(transparent)]
    Prices(PriceStoreError),
    /// An earlier version of the Collection is not opened.
    #[error(transparent)]
    Collection(#[from] CollectionProblem),
    /// The Collection cannot be written.
    #[error(transparent)]
    CollectionStore(CollectionStoreError),
    /// The earlier versions cannot be reached.
    #[error(transparent)]
    Versions(AutosaveError),
    /// The file is the one that the job protects.
    #[error("a protected file would be replaced")]
    Protected,
    /// The file is that of another open Project.
    #[error("the file of another open Project would be replaced")]
    OtherProject,
}

impl Loggable for FileProblem {}

impl From<AutosaveError> for FileProblem {
    fn from(error: AutosaveError) -> Self {
        match error {
            AutosaveError::File(error) => Self::File(error),
            AutosaveError::Write(_) | AutosaveError::Unknown | _ => Self::Versions(error),
        }
    }
}

impl From<CatalogueError> for FileProblem {
    fn from(error: CatalogueError) -> Self {
        match error {
            CatalogueError::File(error) => Self::File(error),
            CatalogueError::TooLarge | _ => Self::Catalogue(error),
        }
    }
}

impl From<CollectionStoreError> for FileProblem {
    fn from(error: CollectionStoreError) -> Self {
        match error {
            CollectionStoreError::File(error) => Self::File(error),
            CollectionStoreError::Content(error) => Self::Write(error),
            CollectionStoreError::Protected | _ => Self::CollectionStore(error),
        }
    }
}

impl From<PriceStoreError> for FileProblem {
    fn from(error: PriceStoreError) -> Self {
        match error {
            PriceStoreError::File(error) => Self::File(error),
            PriceStoreError::Content(error) => Self::Write(error),
            PriceStoreError::Protected | _ => Self::Prices(error),
        }
    }
}
