// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user learns about the problems of the file thread.

use spwk_layout_import::api::LayoutImportError;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_platform::api::FileError;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::PartReport;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::WriteError;
use spwk_store_catalogue::api::CatalogueError;
use spwk_ui::api::AttachFailure;
use spwk_ui::api::ImportFailure;
use spwk_ui::api::MissingPart;
use spwk_ui::api::MissingReason;
use spwk_ui::api::OpenFailure;
use spwk_ui::api::ProjectPart;
use spwk_ui::api::SaveProblem;

use crate::file_problem::FileProblem;

pub(super) fn missing_part(report: PartReport) -> Option<MissingPart> {
    let part = match report.part {
        spwk_format_project::api::PROJECT => ProjectPart::Settings,
        spwk_format_project::api::ARTICLES => ProjectPart::Articles,
        spwk_format_project::api::TRACK => ProjectPart::Track,
        spwk_format_project::api::ATTACHMENTS => ProjectPart::Attachments,
        _ => return None,
    };
    let reason = match report.problem {
        PartProblem::Damaged => MissingReason::Damaged,
        PartProblem::Newer => MissingReason::Newer,
        PartProblem::NotMigrated => MissingReason::NotMigrated,
    };
    Some(MissingPart { part, reason })
}

pub(super) fn open_failure(problem: FileProblem) -> OpenFailure {
    match problem {
        FileProblem::File(FileError::NotFound) => OpenFailure::Missing,
        FileProblem::File(FileError::Denied) => OpenFailure::Denied,
        FileProblem::File(FileError::TooLarge) | FileProblem::Read(ReadError::TooLarge) => {
            OpenFailure::TooLarge
        }
        FileProblem::Read(ReadError::NotThisKind) => OpenFailure::NoProject,
        FileProblem::Read(ReadError::Refused(_)) => OpenFailure::Broken,
        FileProblem::Read(ReadError::OtherPreRelease(version)) => {
            OpenFailure::OtherPreRelease(version)
        }
        FileProblem::Read(ReadError::Newer) => OpenFailure::Newer,
        FileProblem::File(_)
        | FileProblem::Read(_)
        | FileProblem::Write(_)
        | FileProblem::Export(_)
        | FileProblem::Import(_)
        | FileProblem::Layout(_)
        | FileProblem::Attachment(_)
        | FileProblem::NoComponent(_)
        | FileProblem::Catalogue(_)
        | FileProblem::TooManyPrices(_)
        | FileProblem::Prices(_)
        | FileProblem::Collection(_)
        | FileProblem::CollectionStore(_)
        | FileProblem::Versions(_)
        | FileProblem::Protected
        | FileProblem::OtherProject => OpenFailure::Unreadable,
    }
}

pub(super) fn save_problem(problem: &FileProblem) -> SaveProblem {
    match problem {
        FileProblem::File(FileError::NotFound) => SaveProblem::NoFolder,
        FileProblem::File(FileError::Denied) => SaveProblem::Denied,
        FileProblem::File(FileError::NoSpace) => SaveProblem::NoSpace,
        FileProblem::Write(WriteError::TooLarge)
        | FileProblem::Catalogue(CatalogueError::TooLarge)
        | FileProblem::TooManyPrices(_) => SaveProblem::TooLarge,
        FileProblem::Protected => SaveProblem::OwnFile,
        FileProblem::OtherProject => SaveProblem::OtherProject,
        FileProblem::File(_)
        | FileProblem::Read(_)
        | FileProblem::Write(_)
        | FileProblem::Export(_)
        | FileProblem::Import(_)
        | FileProblem::Layout(_)
        | FileProblem::Attachment(_)
        | FileProblem::NoComponent(_)
        | FileProblem::Catalogue(_)
        | FileProblem::Prices(_)
        | FileProblem::Collection(_)
        | FileProblem::CollectionStore(_)
        | FileProblem::Versions(_) => SaveProblem::NotWritten,
    }
}

pub(super) fn import_failure(problem: &FileProblem) -> ImportFailure {
    match problem {
        FileProblem::File(FileError::NotFound) => ImportFailure::Missing,
        FileProblem::File(FileError::Denied) => ImportFailure::Denied,
        FileProblem::File(FileError::TooLarge)
        | FileProblem::Import(ImportError::TooLarge)
        | FileProblem::Layout(LayoutImportError::TooManyObjects) => ImportFailure::TooLarge,
        FileProblem::Import(ImportError::OtherKind) => ImportFailure::OtherKind,
        FileProblem::Import(ImportError::OtherVersion(version)) => {
            ImportFailure::OtherVersion(version.clone())
        }
        FileProblem::Import(ImportError::Damaged) | FileProblem::Layout(_) => {
            ImportFailure::Damaged
        }
        FileProblem::File(_)
        | FileProblem::Read(_)
        | FileProblem::Write(_)
        | FileProblem::Export(_)
        | FileProblem::Import(_)
        | FileProblem::Attachment(_)
        | FileProblem::NoComponent(_)
        | FileProblem::Catalogue(_)
        | FileProblem::TooManyPrices(_)
        | FileProblem::Prices(_)
        | FileProblem::Collection(_)
        | FileProblem::CollectionStore(_)
        | FileProblem::Versions(_)
        | FileProblem::Protected
        | FileProblem::OtherProject => ImportFailure::Unreadable,
    }
}

pub(super) fn attach_failure(problem: &FileProblem) -> AttachFailure {
    match problem {
        FileProblem::File(FileError::NotFound) => AttachFailure::Missing,
        FileProblem::File(FileError::Denied) => AttachFailure::Denied,
        FileProblem::File(FileError::TooLarge) => AttachFailure::TooLarge,
        FileProblem::Attachment(error) => AttachFailure::from(*error),
        FileProblem::File(_)
        | FileProblem::Read(_)
        | FileProblem::Write(_)
        | FileProblem::Export(_)
        | FileProblem::Import(_)
        | FileProblem::Layout(_)
        | FileProblem::NoComponent(_)
        | FileProblem::Catalogue(_)
        | FileProblem::TooManyPrices(_)
        | FileProblem::Prices(_)
        | FileProblem::Collection(_)
        | FileProblem::CollectionStore(_)
        | FileProblem::Versions(_)
        | FileProblem::Protected
        | FileProblem::OtherProject => AttachFailure::Unreadable,
    }
}
