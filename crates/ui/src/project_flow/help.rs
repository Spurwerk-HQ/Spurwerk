// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which place of the user guide belongs to the dialogs about Projects and their files.

use super::ProjectFlow;
use super::step::Goal;
use super::step::Notice;
use super::step::Step;
use crate::browser::GuideTopic;
use crate::list_desk::ListPurpose;
use crate::project_desk::ProjectNotice;

impl ProjectFlow {
    /// The topic of the dialog that is open, if there is one.
    pub(crate) fn topic(&self) -> Option<GuideTopic> {
        let notice = self.notice.as_ref().map(Notice::topic);
        notice.or_else(|| self.step.topic())
    }
}

impl Notice {
    const fn topic(&self) -> GuideTopic {
        match self {
            Self::Project(notice) => match notice {
                ProjectNotice::MissingArticles(_) => GuideTopic::MissingArticles,
                ProjectNotice::NotImported(..) | ProjectNotice::CatalogueNotSaved(_) => {
                    GuideTopic::Imports
                }
                ProjectNotice::LayoutNotImported(..) => GuideTopic::ImportedLayouts,
                ProjectNotice::ListNotImported(ListPurpose::Prices, ..)
                | ProjectNotice::PricesNotSaved(_) => GuideTopic::Prices,
                ProjectNotice::ListNotImported(ListPurpose::Parts, ..) => GuideTopic::PartsFile,
                ProjectNotice::NotExported(..) => GuideTopic::Export,
                ProjectNotice::NotAttached(..) => GuideTopic::ProjectFiles,
                ProjectNotice::NotKept(_) | ProjectNotice::FilesLost => GuideTopic::Versions,
                ProjectNotice::VehiclesNotImported(..) | ProjectNotice::Collection(_) => {
                    GuideTopic::Collection
                }
                ProjectNotice::CatalogueUnread(_) | ProjectNotice::PricesUnread => GuideTopic::Data,
                ProjectNotice::OpenedReadOnly
                | ProjectNotice::NotOpened(..)
                | ProjectNotice::NotSaved(..) => GuideTopic::Project,
            },
            Self::LeftUnsaved(..) => GuideTopic::Versions,
            Self::Articles(..) => GuideTopic::Moving,
        }
    }
}

impl Step {
    const fn topic(&self) -> Option<GuideTopic> {
        Some(match self {
            Self::Idle => return None,
            Self::Choosing(goal) => goal.topic(),
            Self::Listing(_) => GuideTopic::Versions,
            Self::AskingCollection(_)
            | Self::SavingCollection(_)
            | Self::ChoosingVehicles(_)
            | Self::AddingVehicles(_) => GuideTopic::Collection,
            Self::Exporting(_) => GuideTopic::Export,
            Self::PreviewingLayout(_) => GuideTopic::ImportedLayouts,
            Self::ListingPrices(_) | Self::Pricing(..) | Self::ImportingPrices(_) => {
                GuideTopic::Prices
            }
            Self::ImportingParts(_) => GuideTopic::PartsFile,
            Self::ShowingDataSets(_) | Self::Importing(_) => GuideTopic::Imports,
            Self::ShowingAttachments(_) | Self::Describing(_) | Self::Attaching(_) => {
                GuideTopic::ProjectFiles
            }
            Self::Settling(_)
            | Self::Asking(_)
            | Self::Switching(_)
            | Self::Opening
            | Self::Saving(_) => GuideTopic::Project,
        })
    }
}

impl Goal {
    const fn topic(&self) -> GuideTopic {
        match self {
            Self::Open | Self::Save(_) => GuideTopic::Project,
            Self::Export(_) => GuideTopic::Export,
            Self::Import => GuideTopic::Imports,
            Self::ImportLayout => GuideTopic::ImportedLayouts,
            Self::ImportVehicles => GuideTopic::Collection,
            Self::ImportPrices(_) => GuideTopic::Prices,
            Self::ImportParts(_) => GuideTopic::PartsFile,
            Self::Attach(_) | Self::ExportAttachment(_) => GuideTopic::ProjectFiles,
        }
    }
}
