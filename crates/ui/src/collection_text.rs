// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about the Collection and its file.

use spwk_collection::api::CollectionCommandError;
use spwk_collection::api::CollectionEdit;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;

use crate::collection_desk::CollectionFault;
use crate::collection_desk::CollectionNotice;
use crate::project_desk::SaveProblem;

/// The label of the command that undoes `edit`, or of the command as such.
pub(crate) fn undo_label(edit: Option<CollectionEdit>, translator: &Translator) -> String {
    edit_label(MessageId::new("collection-undo"), edit, translator)
}

/// The label of the command that does `edit` again, or of the command as such.
pub(crate) fn redo_label(edit: Option<CollectionEdit>, translator: &Translator) -> String {
    edit_label(MessageId::new("collection-redo"), edit, translator)
}

fn edit_label(id: MessageId, edit: Option<CollectionEdit>, translator: &Translator) -> String {
    let edit = match edit {
        Some(CollectionEdit::AddVehicles) => "add",
        Some(CollectionEdit::ChangeVehicle) => "change",
        Some(CollectionEdit::RemoveVehicles) => "remove",
        Some(CollectionEdit::RestoreVersion) => "restore",
        Some(_) | None => "none",
    };
    translator.text_with(id, &Arguments::new().text("edit", edit))
}

/// The title and the text of `notice`.
pub(crate) const fn notice(notice: CollectionNotice) -> (MessageId, MessageId) {
    match notice {
        CollectionNotice::ReadOnly(fault) => (
            MessageId::new("collection-read-only-title"),
            read_only(fault),
        ),
        CollectionNotice::NotSaved(problem) => (
            MessageId::new("collection-not-saved-title"),
            not_saved(problem),
        ),
        CollectionNotice::NotKept(_) => (
            MessageId::new("autosave-failed-title"),
            MessageId::new("collection-not-kept"),
        ),
        CollectionNotice::Refused(CollectionCommandError::Full) => (
            MessageId::new("collection-not-changed-title"),
            MessageId::new("collection-full"),
        ),
        CollectionNotice::Refused(_) => (
            MessageId::new("collection-not-changed-title"),
            MessageId::new("collection-vehicle-gone"),
        ),
        CollectionNotice::VersionNotOpened => (
            MessageId::new("collection-not-changed-title"),
            MessageId::new("collection-version-unreadable"),
        ),
    }
}

/// Why the Collection can only be read, and what helps.
pub(crate) const fn read_only(fault: CollectionFault) -> MessageId {
    match fault {
        CollectionFault::Unreachable => MessageId::new("collection-unreachable"),
        CollectionFault::Damaged => MessageId::new("collection-damaged"),
        CollectionFault::OtherVersion => MessageId::new("collection-other-version"),
    }
}

const fn not_saved(problem: SaveProblem) -> MessageId {
    match problem {
        SaveProblem::NoSpace => MessageId::new("collection-save-no-space"),
        SaveProblem::Denied => MessageId::new("collection-save-denied"),
        SaveProblem::TooLarge => MessageId::new("collection-save-too-large"),
        SaveProblem::NoFolder
        | SaveProblem::OwnFile
        | SaveProblem::OtherProject
        | SaveProblem::NotWritten => MessageId::new("collection-save-not-written"),
    }
}
