// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How far the user has come with files, and what waits for an answer.

use std::collections::BTreeSet;

use spwk_catalogue::api::ArticleId;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_ports_interchange::api::ListImporterDescriptor;
use spwk_shared_kernel::api::ObjectId;

use super::ArticleObstacle;
use super::attachments::AttachmentCopy;
use crate::api::Ending;
use crate::attachment_dialog::AttachmentDialog;
use crate::attachment_form::AttachmentForm;
use crate::data_set_dialog::DataSetDialog;
use crate::export_dialog::Export;
use crate::export_dialog::ExportDialog;
use crate::import_dialog::ImportDialog;
use crate::layout_dialog::LayoutDialog;
use crate::parts_import_dialog::PartsImportDialog;
use crate::price_dialog::PriceDialog;
use crate::price_form::PriceForm;
use crate::price_import_dialog::PriceImportDialog;
use crate::project_desk::KeptVersion;
use crate::project_desk::ProjectNotice;
use crate::project_list_dialog::ProjectListDialog;
use crate::vehicle_import_dialog::VehicleImportDialog;
use crate::version_dialog::VersionDialog;
use crate::version_dialog::VersionSubject;

/// What puts Projects away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Next {
    /// Closes the shown one.
    Close,
    /// Closes all of them with the window, for what comes after it.
    Quit(Ending),
}

/// What a file is chosen for.
#[derive(Clone, Debug)]
pub(super) enum Goal {
    Open,
    /// Saving, and then what waits for it.
    Save(Option<Next>),
    Export(Export),
    Import(CatalogueImporterDescriptor),
    ImportLayout,
    /// Reading vehicles for the Collection.
    ImportVehicles,
    /// Reading a price list.
    ImportPrices(ListImporterDescriptor),
    /// Reading a list of parts.
    ImportParts(ListImporterDescriptor),
    /// Adding a file to this note.
    Attach(ObjectId),
    /// Writing a file of a note.
    ExportAttachment(AttachmentCopy),
}

/// How far the user has come. Until the way is done, the window takes no other command.
#[derive(Debug, Default)]
pub(super) enum Step {
    #[default]
    Idle,
    /// Waits for what was asked for before, to know whether anything is unsaved.
    Settling(Next),
    /// Asks what happens with unsaved changes.
    Asking(Next),
    /// Asks what happens with unsaved changes of the Collection before the program ends.
    AskingCollection(Ending),
    Choosing(Goal),
    /// Lets the user choose an earlier version.
    Listing(VersionDialog),
    /// Lets the user choose which open Project is shown.
    Switching(ProjectListDialog),
    /// Lets the user choose what is exported.
    Exporting(Box<ExportDialog>),
    /// Shows what was imported.
    ShowingDataSets(DataSetDialog),
    /// Shows what an import would bring.
    Importing(ImportDialog),
    /// Shows what a layout of another program holds.
    PreviewingLayout(LayoutDialog),
    /// Lets the user choose the vehicles of a file for the Collection.
    ChoosingVehicles(Box<VehicleImportDialog>),
    /// Waits for these vehicles to be in the Collection.
    AddingVehicles(AddedVehicles),
    /// Shows the prices of the user.
    ListingPrices(PriceDialog),
    /// Asks for the price of an article, from the list of the prices or without it.
    Pricing(PriceForm, Option<PriceDialog>),
    /// Shows what a price list would change.
    ImportingPrices(Box<PriceImportDialog>),
    /// Shows what a list of parts holds.
    ImportingParts(Box<PartsImportDialog>),
    /// Shows the files of a note.
    ShowingAttachments(AttachmentDialog),
    /// Asks what a file of a note is.
    Describing(AttachmentForm),
    /// Waits for a file that is read for this note.
    Attaching(ObjectId),
    Opening,
    Saving(Next),
    /// Waits for the Collection to be written before the program ends.
    SavingCollection(Ending),
}

/// Vehicles on their way into the Collection.
#[derive(Clone, Copy, Debug)]
pub(super) struct AddedVehicles {
    pub(super) count: usize,
    /// How many the Collection held before.
    pub(super) before: usize,
}

/// Something that the user has to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Notice {
    Project(ProjectNotice),
    /// Unsaved changes are left from the time before this start.
    LeftUnsaved(VersionSubject, KeptVersion),
    /// These articles keep a command from being carried out.
    Articles(ArticleObstacle, BTreeSet<ArticleId>),
}

/// What the user answers to unsaved changes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Answer {
    Save,
    Discard,
}
