// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The open Project as the window sees it, and what the window asks of it (04 §5.1).

use std::fmt::Debug;
use std::sync::Arc;
use std::time::SystemTime;

use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::CatalogueCommand;
use spwk_catalogue::api::CatalogueHistory;
use spwk_catalogue::api::ImportedSet;
use spwk_document::api::Document;
use spwk_image_decoder::api::Thumbnail;
use spwk_l10n::api::Languages;
use spwk_layout_import::api::Suggestions;
use spwk_plan_check::api::Finding;
use spwk_ports_component::api::ComponentId;
use spwk_ports_platform::api::FileLocation;
use spwk_prices::api::PriceCommand;
use spwk_prices::api::PriceHistory;
use spwk_prices::api::PriceList;
use spwk_project::api::Command;
use spwk_project::api::CommandError;
use spwk_project::api::EditSummary;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::ObjectId;

use crate::attachment_desk::AttachFailure;
use crate::autosave::Autosave;
use crate::catalogue_desk::ImportFailure;
use crate::catalogue_desk::ImportPreview;
use crate::catalogue_desk::MissingCollection;
use crate::catalogue_desk::UnreadSets;
use crate::collection_desk::CollectionNotice;
use crate::collection_desk::CollectionRequest;
use crate::collection_desk::CollectionState;
use crate::layout_preview::LayoutPreview;
use crate::list_desk::ListPreview;
use crate::list_desk::ListPurpose;
use crate::list_desk::ListRequest;
use crate::vehicle_preview::VehiclePreview;

/// Holds the open Projects outside the window's thread. No call waits.
pub trait ProjectDesk: Debug {
    /// Asks for something to be done after everything asked before.
    fn ask(&mut self, request: ProjectRequest);

    /// The newest state.
    fn state(&mut self) -> &ProjectState;

    /// The next message for the user, each only once.
    fn take_message(&mut self) -> Option<ProjectMessage>;
}

/// What the window asks for.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ProjectRequest {
    /// Begins an empty Project and shows it.
    New,
    /// Opens the Project of a file and shows it.
    Open(FileLocation),
    /// Shows the open Project with this number.
    Show(u64),
    /// Puts the shown Project away, whose changes are saved or not wanted, and shows another one.
    Close,
    /// Puts every open Project away like that.
    CloseAll,
    /// Writes the Project over its file, and the Collection over its own if it has changes.
    Save,
    /// Writes the Project into another file, which then is its file, and the Collection likewise.
    SaveAs(FileLocation),
    /// Writes a file for other programs and people; the Project keeps its own.
    Export(FileLocation, ExportJob),
    /// Edits the Project.
    Edit(Command),
    /// Reads a file and adds it to this note.
    Attach(ObjectId, FileLocation),
    /// Makes an image ready for the screen.
    ReadImage(Box<Attachment>),
    /// Undoes the last edit.
    Undo,
    /// Does the last undone edit again.
    Redo,
    /// Changes how the program keeps earlier versions.
    Autosave(Autosave),
    /// Sets documents in one of these languages from now on.
    Languages(Languages),
    /// Opens an earlier version as a Project without a file and shows it.
    OpenVersion(VersionKey),
    /// Notes that the unsaved changes of an earlier version are not wanted.
    GiveUp(VersionKey),
    /// Reads what a file of another program would bring into the Catalogue.
    PreviewImport(FileLocation),
    /// Reads a layout of another program.
    ReadLayout(FileLocation),
    /// Reads the vehicles in a file of another program.
    ReadVehicles(FileLocation),
    /// Opens the layout that was read as a Project without a file and shows it.
    OpenLayout(Arc<LayoutPreview>, Suggestions),
    /// Changes the Catalogue.
    ChangeCatalogue(CatalogueCommand),
    /// Takes the last change of the Catalogue back.
    UndoCatalogue,
    /// Does the change of the Catalogue again that was taken back last.
    RedoCatalogue,
    /// Reads a list of articles.
    ReadList(ListRequest),
    /// Changes the prices of the user.
    ChangePrices(PriceCommand),
    /// Takes the last change of the prices back.
    UndoPrices,
    /// Does the change of the prices again that was taken back last.
    RedoPrices,
    /// Works with the Collection.
    Collection(CollectionRequest),
}

/// What is written for other programs and people.
#[derive(Clone, Debug)]
pub enum ExportJob {
    /// The Project as it is when its turn comes.
    Project {
        /// The exporter.
        exporter: ComponentId,
        /// The tag of the language in which articles are named.
        language: String,
        /// The list that the user has opened from a file; empty without one.
        listed: Arc<ListedParts>,
    },
    /// A document as the user saw it.
    Document {
        /// The exporter.
        exporter: ComponentId,
        /// The document.
        document: Arc<Document>,
        /// The exporter of the Project whose file goes into the document.
        data: Option<ComponentId>,
        /// The list that the user has opened from a file; empty without one.
        listed: Arc<ListedParts>,
    },
    /// A file that belongs to a note, as the Project holds it.
    Attachment(Box<Attachment>),
}

/// Tells an earlier version from all others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VersionKey {
    /// The number of its Project among those with earlier versions.
    pub project: u64,
    /// Its number among the versions of the Project.
    pub number: u64,
}

/// An earlier version of a Project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptVersion {
    /// Tells it from the others.
    pub key: VersionKey,
    /// The name of its Project, if that had a file.
    pub name: Option<String>,
    /// When it was kept.
    pub time: SystemTime,
    /// Whether it holds changes that were neither saved nor given up.
    pub is_unsaved: bool,
}

/// One of the open Projects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedProject {
    /// Tells it from every other Project that was open since the start.
    pub opening: u64,
    /// Its file, if there is one.
    pub file: Option<FileLocation>,
    /// What it is called without a file, if it had a name before.
    pub name: Option<String>,
    /// Whether it differs from its file.
    pub changes: Changes,
}

/// The shown Project at one moment.
#[derive(Clone, Debug, Default)]
pub struct ProjectState {
    /// The Project, a new one after every edit.
    pub project: Arc<Project>,
    /// Tells it from every other Project that was open since the start.
    pub opening: u64,
    /// All open Projects, in the order in which they were opened.
    pub open: Arc<[OpenedProject]>,
    /// Its file, if there is one.
    pub file: Option<FileLocation>,
    /// What a Project without a file is called, if it had a name before.
    pub name: Option<String>,
    /// What the user can do with it.
    pub access: ProjectAccess,
    /// Whether it differs from its file.
    pub changes: Changes,
    /// The edit that can be undone.
    pub undo: Option<EditSummary>,
    /// The edit that can be done again.
    pub redo: Option<EditSummary>,
    /// Whether something that was asked for is still going on.
    pub work: Work,
    /// What the checks found last, the worst first.
    pub findings: Arc<[Finding]>,
    /// Whether the checks have not seen the Project yet.
    pub checks: Work,
    /// The earlier versions of all Projects, the newest first.
    pub versions: Arc<[KeptVersion]>,
    /// The newest changes that the program kept before it ended without saving them.
    pub left_unsaved: Option<KeptVersion>,
    /// The articles that a layout can be planned with.
    pub catalogue: Arc<Catalogue>,
    /// What can be undone and done again in the Catalogue.
    pub catalogue_history: CatalogueHistory,
    /// The prices of the user, which serve every Project.
    pub prices: Arc<PriceList>,
    /// What can be undone and done again in the prices.
    pub price_history: PriceHistory,
    /// What the user owns, which serves every Project.
    pub collection: CollectionState,
}

impl ProjectState {
    /// Another open Project whose closing would lose something.
    #[must_use]
    pub fn other_unsaved(&self) -> Option<u64> {
        let mut others = self.open.iter();
        let other = others
            .find(|other| other.opening != self.opening && other.changes == Changes::Unsaved)?;
        Some(other.opening)
    }
}

/// Whether a Project differs from its file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Changes {
    /// The file holds everything, or there is nothing to hold yet.
    #[default]
    None,
    /// Closing the Project would lose something.
    Unsaved,
}

/// Whether something that was asked for is still going on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Work {
    /// Everything is done.
    #[default]
    Done,
    /// The state may still change on its own.
    Busy,
}

/// What the user can do with a Project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ProjectAccess {
    /// Change it and save it.
    #[default]
    Editable,
    /// Only look at it, because these parts are missing. Without any, the file as a whole holds
    /// something that only a newer version knows.
    ReadOnly(Vec<MissingPart>),
}

impl ProjectAccess {
    /// Whether what was read may go into another file: only where nothing that a newer version
    /// wrote would be lost.
    #[must_use]
    pub fn allows_copy(&self) -> bool {
        match self {
            Self::Editable => true,
            Self::ReadOnly(missing) => {
                let is_from_newer = |part: &MissingPart| part.reason == MissingReason::Newer;
                !missing.is_empty() && !missing.iter().any(is_from_newer)
            }
        }
    }
}

/// A part of the file that could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissingPart {
    /// The part.
    pub part: ProjectPart,
    /// Why it is missing.
    pub reason: MissingReason,
}

/// A part of a Project's file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProjectPart {
    /// The settings of the Project.
    Settings,
    /// The articles that the Project uses.
    Articles,
    /// The track plan.
    Track,
    /// Files that belong to notes.
    Attachments,
}

/// Why a part is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingReason {
    /// The part is damaged.
    Damaged,
    /// A newer version of the program wrote it.
    Newer,
    /// An earlier version of the program wrote it, and it cannot be carried over to this one.
    NotMigrated,
}

/// What the user learns about what was asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum ProjectMessage {
    /// The export into the file with this name is done.
    Exported(String),
    /// This is what an import would bring.
    Preview(Arc<ImportPreview>),
    /// This is what a layout of another program holds.
    Layout(Arc<LayoutPreview>),
    /// These are the vehicles in a file of another program.
    Vehicles(Arc<VehiclePreview>),
    /// This is what a list of articles holds.
    List(Arc<ListPreview>),
    /// A file belongs to this note now, as its last one.
    Attached(ObjectId),
    /// The image with this content is ready for the screen, or cannot be read.
    Image(ContentHash, Option<Arc<Thumbnail>>),
    /// The Project did not take the last edit.
    Refused(CommandError),
    /// These articles are in the Catalogue now.
    Imported(Arc<ImportedSet>),
    /// This version of the Collection took the place of its damaged file, or an empty one did.
    CollectionRecovered(Option<KeptVersion>),
    /// Something that the user has to read.
    Notice(ProjectNotice),
}

impl From<ProjectNotice> for ProjectMessage {
    fn from(notice: ProjectNotice) -> Self {
        Self::Notice(notice)
    }
}

/// Something that the user has to read before going on.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProjectNotice {
    /// The Project was opened, but can only be looked at.
    OpenedReadOnly,
    /// The file with this name was not opened; the Project before it stays.
    NotOpened(String, OpenFailure),
    /// The file with this name was not written.
    NotSaved(String, SaveProblem),
    /// The export into the file with this name failed.
    NotExported(String, SaveProblem),
    /// The program could not keep a version of the open Project.
    NotKept(SaveProblem),
    /// Pieces of the opened Project have no shape until this data is imported.
    MissingArticles(Vec<MissingCollection>),
    /// The file with this name cannot be imported.
    NotImported(String, ImportFailure),
    /// The layout in the file with this name cannot be opened.
    LayoutNotImported(String, ImportFailure),
    /// The vehicles in the file with this name cannot be imported.
    VehiclesNotImported(String, ImportFailure),
    /// The file with this name was not attached.
    NotAttached(String, AttachFailure),
    /// The Catalogue could not be changed.
    CatalogueNotSaved(SaveProblem),
    /// Some files of the Catalogue cannot be used.
    CatalogueUnread(UnreadSets),
    /// The list in the file with this name cannot be read.
    ListNotImported(ListPurpose, String, ImportFailure),
    /// The prices of the user could not be changed.
    PricesNotSaved(SaveProblem),
    /// The file with the prices of the user cannot be used.
    PricesUnread,
    /// Nothing can be read or written any more until the program starts again.
    FilesLost,
    /// Something about the Collection.
    Collection(CollectionNotice),
}

/// Why a file was not opened.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OpenFailure {
    /// There is no such file.
    Missing,
    /// The file is protected.
    Denied,
    /// The file is larger than a Project's file can be.
    TooLarge,
    /// The file is no Project or incomplete.
    NoProject,
    /// The file breaks a rule of the format.
    Broken,
    /// A pre-release with this version wrote the file.
    OtherPreRelease(String),
    /// A newer version wrote the file.
    Newer,
    /// The platform cannot read the file.
    Unreadable,
}

/// Why a file was not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SaveProblem {
    /// The folder is missing.
    NoFolder,
    /// The file or its folder is protected.
    Denied,
    /// The disk is full.
    NoSpace,
    /// The Project is larger than its file may be.
    TooLarge,
    /// The file is that of the open Project, which this must not replace.
    OwnFile,
    /// The file is that of another open Project.
    OtherProject,
    /// The platform cannot write the file.
    NotWritten,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_never_loses_what_a_newer_version_wrote() {
        let missing = |reasons: &[MissingReason]| {
            let part = |reason: &MissingReason| MissingPart {
                part: ProjectPart::Track,
                reason: *reason,
            };
            ProjectAccess::ReadOnly(reasons.iter().map(part).collect())
        };
        let (damaged, newer) = (MissingReason::Damaged, MissingReason::Newer);
        assert!(ProjectAccess::Editable.allows_copy());
        assert!(missing(&[damaged, MissingReason::NotMigrated]).allows_copy());
        assert!(!missing(&[]).allows_copy());
        assert!(!missing(&[damaged, newer]).allows_copy());
    }
}
