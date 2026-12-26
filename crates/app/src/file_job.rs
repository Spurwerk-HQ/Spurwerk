// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the thread for files is asked for, and what it answers.

use std::sync::Arc;

use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Catalogue;
use spwk_image_decoder::api::Thumbnail;
use spwk_l10n::api::Languages;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_storage::api::Opened;
use spwk_prices::api::PriceList;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui::api::Autosave;
use spwk_ui::api::ExportJob;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::ListRequest;
use spwk_ui::api::UnreadPrices;
use spwk_ui::api::UnreadSets;
use spwk_ui::api::VersionKey;

use crate::catalogue_keeper::CatalogueChange;
use crate::catalogue_keeper::ChangedCatalogue;
use crate::catalogue_keeper::ReadLayout;
use crate::collection_keeper::CollectionJob;
use crate::collection_keeper::CollectionResult;
use crate::collection_keeper::FoundCollection;
use crate::file_problem::FileProblem;
use crate::price_keeper::ChangedPrices;
use crate::price_keeper::PriceChange;

/// A note of the Project that was opened as this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NotePlace {
    pub(crate) opening: u64,
    pub(crate) note: ObjectId,
}

/// Something to do with a file.
#[derive(Debug)]
pub(crate) enum FileJob {
    /// Reads a Project, unless it is open already.
    Read {
        /// The number that the Project gets.
        opening: u64,
        /// Its file.
        file: FileLocation,
        /// The open Projects that have a file.
        open: Vec<(u64, FileLocation)>,
    },
    /// Reads an earlier version of a Project, which gets this number.
    ReadVersion(u64, KeptVersion),
    /// Writes a Project.
    Write {
        /// The number of the Project.
        opening: u64,
        /// The file to write.
        file: FileLocation,
        /// The name of the Project in that file.
        name: String,
        /// A file that is never replaced.
        protected: Option<FileLocation>,
        /// The files of the other open Projects, which are never replaced either.
        others: Vec<FileLocation>,
        /// What to write.
        project: Box<Project>,
        /// The number of the state that `project` is.
        state: u64,
    },
    /// Writes a file for other programs and people.
    Export {
        /// The file to write.
        file: FileLocation,
        /// The files of the open Projects, which are never replaced.
        protected: Vec<FileLocation>,
        /// What to write.
        job: ExportJob,
        /// The open Project.
        project: Arc<Project>,
    },
    /// Keeps a version of an open Project, which has unsaved changes.
    Keep {
        /// The number of the Project.
        opening: u64,
        /// Its file, if it has one.
        file: Option<FileLocation>,
        /// Its name, if it has one.
        name: Option<String>,
        /// What to keep.
        project: Box<Project>,
        /// The number of the state that `project` is.
        state: u64,
    },
    /// Reads a file that is to belong to this note.
    Attach(NotePlace, FileLocation),
    /// Makes an image ready for the screen.
    ReadImage(Box<Attachment>),
    /// Notes something about earlier versions.
    Note(VersionNote),
    /// Reads what a file of another program would bring into the Catalogue.
    Preview(FileLocation),
    /// Reads a layout of another program.
    ReadLayout(FileLocation),
    /// Reads the vehicles in a file of another program.
    ReadVehicles(FileLocation),
    /// Changes the Catalogue.
    Change(CatalogueChange),
    /// Sets documents in one of these languages from now on.
    Languages(Languages),
    /// Reads a list of articles.
    ReadList(ListRequest),
    /// Changes the prices of the user.
    ChangePrices(PriceChange),
    /// Works with the Collection.
    Collection(CollectionJob),
}

/// What the earlier versions have to follow.
#[derive(Clone, Copy, Debug)]
pub(crate) enum VersionNote {
    /// The user keeps versions in another way.
    Autosave(Autosave),
    /// The Project with this number is put away, with its changes saved or not wanted.
    Left(u64),
    /// Every open Project is put away like that, and the Collection too.
    AllLeft,
    /// The Project with this number is again as its file holds it.
    Undone(u64),
    /// The unsaved changes of a version are not wanted.
    GivenUp(VersionKey),
}

/// What the thread finds in the data root when it begins.
#[derive(Debug)]
pub(crate) struct Start {
    pub(crate) catalogue: Arc<Catalogue>,
    /// How many files of the Catalogue cannot be used.
    pub(crate) unread: UnreadSets,
    /// The prices, or that their file cannot be used.
    pub(crate) prices: Result<Arc<PriceList>, UnreadPrices>,
    pub(crate) collection: FoundCollection,
}

/// What became of a job.
#[derive(Debug)]
pub(crate) enum FileResult {
    /// The thread begins and knows the earlier versions and the files of the user.
    Started(Start),
    /// The Project with this number was read or not.
    Read(u64, FileLocation, Result<Opened<Project>, FileProblem>),
    /// The file is that of the open Project with this number.
    IsOpen(u64),
    /// An earlier version, which gets this number, was read or not.
    ReadVersion(u64, KeptVersion, Result<Opened<Project>, FileProblem>),
    /// A state of the Project with the first number was written or not.
    Written(u64, FileLocation, u64, Result<(), FileProblem>),
    /// The file was written for other programs or not.
    Exported(FileLocation, Result<(), FileProblem>),
    /// A state of the Project with the first number was kept or not.
    Kept(u64, u64, Result<(), FileProblem>),
    /// A file for this note was read or not.
    Attached(NotePlace, FileLocation, Result<Attachment, FileProblem>),
    /// The image with this content is ready for the screen or cannot be read.
    Image(ContentHash, Option<Thumbnail>),
    /// The versions follow what was noted.
    Noted,
    /// This is what an import would bring.
    Previewed(FileLocation, Result<ImportedArticles, FileProblem>),
    /// This is the layout in the file.
    LayoutRead(FileLocation, Result<Box<ReadLayout>, FileProblem>),
    /// These are the vehicles in the file.
    VehiclesRead(FileLocation, Result<ImportedVehicles, FileProblem>),
    /// The Catalogue after a change, if it was made.
    Changed(CatalogueChange, Result<ChangedCatalogue, FileProblem>),
    /// This is the list in the file.
    ListRead(ListRequest, Result<ImportedList, FileProblem>),
    /// The prices after a change, if it was made.
    PricesChanged(Result<ChangedPrices, FileProblem>),
    /// What became of a job with the Collection.
    Collection(CollectionResult),
}
