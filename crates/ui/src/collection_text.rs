// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about the Collection and its file.

use std::time::SystemTime;

use spwk_collection::api::CollectionCommandError;
use spwk_collection::api::CollectionEdit;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;

use crate::collection_desk::CollectionFault;
use crate::collection_desk::CollectionNotice;
use crate::project_desk::KeptVersion;
use crate::project_desk::SaveProblem;
use crate::version_text;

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

/// The title and the text of `notice`, while `versions` are kept.
pub(crate) fn notice(
    notice: CollectionNotice,
    versions: &[KeptVersion],
    translator: &Translator,
) -> (MessageId, String) {
    let (title, text) = match notice {
        CollectionNotice::ReadOnly(fault) => {
            let title = MessageId::new("collection-read-only-title");
            return (title, read_only(fault, versions, translator));
        }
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
        CollectionNotice::NotRecovered(problem) => (
            MessageId::new("collection-not-recovered-title"),
            not_recovered(problem),
        ),
    };
    (title, translator.text(text).into_owned())
}

/// Why the Collection can only be read, and what helps while `versions` are kept.
pub(crate) fn read_only(
    fault: CollectionFault,
    versions: &[KeptVersion],
    translator: &Translator,
) -> String {
    let id = match fault {
        CollectionFault::Unreachable => MessageId::new("collection-unreachable"),
        CollectionFault::OtherVersion => MessageId::new("collection-other-version"),
        CollectionFault::Damaged => match versions.first() {
            Some(newest) => {
                let id = MessageId::new("collection-damaged-with-versions");
                return with_age(id, newest, translator);
            }
            None => MessageId::new("collection-damaged-without-versions"),
        },
    };
    translator.text(id).into_owned()
}

/// The label of the button that replaces a damaged file while `versions` are kept.
pub(crate) const fn recover_label(versions: &[KeptVersion]) -> MessageId {
    if versions.is_empty() {
        MessageId::new("collection-recover-empty")
    } else {
        MessageId::new("collection-recover")
    }
}

/// Says that `version`, or an empty Collection, took the place of the damaged file.
pub(crate) fn recovered(version: Option<&KeptVersion>, translator: &Translator) -> String {
    let Some(version) = version else {
        let empty = MessageId::new("collection-recovered-empty");
        return translator.text(empty).into_owned();
    };
    with_age(MessageId::new("collection-recovered"), version, translator)
}
fn with_age(id: MessageId, version: &KeptVersion, translator: &Translator) -> String {
    let age = version_text::age(version, SystemTime::now(), translator);
    translator.text_with(id, &Arguments::new().text("age", &age))
}

const fn not_recovered(problem: SaveProblem) -> MessageId {
    match problem {
        SaveProblem::NoSpace => MessageId::new("collection-recover-no-space"),
        SaveProblem::Denied => MessageId::new("collection-recover-denied"),
        SaveProblem::TooLarge
        | SaveProblem::NoFolder
        | SaveProblem::OwnFile
        | SaveProblem::OtherProject
        | SaveProblem::NotWritten => MessageId::new("collection-recover-not-written"),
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
