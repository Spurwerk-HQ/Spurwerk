// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Deleting the data of the program without a window (ADR-0015 rule 6).

use spwk_data_root::api::DataRootError;
use spwk_data_root::api::KeptData;
use spwk_data_root::api::Problem;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::MessageId;

/// Whether everything is gone that had to go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Removal {
    Complete,
    Incomplete,
}

/// Deletes what the running version keeps in its own folder. The data roots that the user chose
/// instead stay, because other computers may use them.
///
/// `tell` gets a sentence about each folder.
pub(crate) fn run(kept: &KeptData, translator: &Translator, tell: impl Fn(&str)) -> Removal {
    let say = |id, folder: &FileLocation| {
        let folder = folder.as_path().to_string_lossy();
        tell(&translator.text_with(id, &Arguments::new().text("folder", &folder)));
    };
    let explain = |error: &DataRootError| say(reason(error.problem), &error.folder);
    match kept.overrides(&NativeFileService) {
        Ok(folders) => {
            for one in folders {
                say(MessageId::new("removal-chosen-left"), &one.folder);
            }
        }
        Err(error) => explain(&error),
    }
    let Some(own) = kept.own() else {
        return Removal::Complete;
    };
    match kept.remove(&NativeFileService, &own.folder) {
        Ok(()) => {
            say(MessageId::new("removal-deleted"), &own.folder);
            Removal::Complete
        }
        Err(error) => {
            explain(&error);
            Removal::Incomplete
        }
    }
}

const fn reason(problem: Problem) -> MessageId {
    match problem {
        Problem::InUse => MessageId::new("removal-in-use"),
        Problem::Foreign => MessageId::new("removal-foreign"),
        Problem::Newer | Problem::Damaged | Problem::File(_) | _ => MessageId::new("removal-disk"),
    }
}
