// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Telling the user why the program does not start.

use std::io;
use std::io::Write;

use spwk_data_root::api::DataRootError;
use spwk_data_root::api::Problem;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::LocateError;
use spwk_shared_kernel::api::MessageId;

use crate::command_line::UsageError;

/// The language of messages before the settings are read.
const LANGUAGE: &str = "en-GB";

/// Writes the reason to the standard error output.
pub(crate) fn tell(error: &anyhow::Error) {
    let text = message(error).unwrap_or_else(|| format!("{error:#}"));
    // There is no other place to report to when this output is closed.
    let _written = writeln!(io::stderr(), "{text}");
}

/// The sentence for an error the user can do something about.
fn message(error: &anyhow::Error) -> Option<String> {
    let packs = spwk_l10n::api::bundled_packs().ok()?;
    let translator = Translator::new(&packs, LANGUAGE).ok()?;
    if let Some(error) = error.downcast_ref::<DataRootError>() {
        let folder = error.folder.as_path().to_string_lossy();
        let arguments = Arguments::new().text("folder", &folder);
        return Some(translator.text_with(problem_id(error.problem), &arguments));
    }
    if let Some(error) = error.downcast_ref::<LocateError>() {
        let id = match error {
            LocateError::InvalidPath => MessageId::new("start-data-root-invalid"),
            LocateError::NoDefault | _ => MessageId::new("start-data-root-unknown"),
        };
        return Some(translator.text(id).into_owned());
    }
    let (id, option) = match error.downcast_ref::<UsageError>()? {
        UsageError::Unknown(option) => (MessageId::new("start-option-unknown"), option.as_str()),
        UsageError::MissingValue(option) => (MessageId::new("start-option-without-value"), *option),
    };
    Some(translator.text_with(id, &Arguments::new().text("option", option)))
}

fn problem_id(problem: Problem) -> MessageId {
    match problem {
        Problem::Foreign => MessageId::new("start-data-root-foreign"),
        Problem::InUse => MessageId::new("start-data-root-in-use"),
        Problem::Newer => MessageId::new("start-data-root-newer"),
        Problem::Damaged => MessageId::new("start-data-root-damaged"),
        Problem::File(FileError::NoSpace) => MessageId::new("start-data-root-no-space"),
        Problem::File(_) | _ => MessageId::new("start-data-root-inaccessible"),
    }
}
