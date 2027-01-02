// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What goes wrong at the start and how the user learns of it.

use std::io;
use std::io::Write;

use spwk_data_root::api::DataRootError;
use spwk_data_root::api::Problem;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::LocateError;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::escaped;
use spwk_store_settings::api::SettingsProblem;

use crate::command_line::UsageError;
use crate::log::event::Loggable;
use crate::user_packs::PackRefusal;

/// A problem of the start; its text repeats nothing the user wrote and names no path.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum StartError {
    /// The command line cannot be followed.
    #[error("the command line has an unknown option or lacks a value")]
    Usage(UsageError),
    /// No folder for the data was found.
    #[error(transparent)]
    Locate(#[from] LocateError),
    /// The data root or its list of overrides cannot be used.
    #[error(transparent)]
    DataRoot(#[from] DataRootError),
    /// A restore that was due could not be carried out.
    #[error("the restore failed and was taken back")]
    NotRestored,
    /// Not all settings can be used.
    #[error(transparent)]
    Settings(#[from] SettingsProblem),
    /// A language pack of the user cannot be used.
    #[error("a language pack of the user cannot be used")]
    LanguagePack {
        /// The name of its folder.
        name: String,
        refusal: PackRefusal,
    },
    /// A theme of the user cannot be used.
    #[cfg(feature = "desktop")]
    #[error("a theme of the user cannot be used")]
    ThemePack {
        /// The name of its folder.
        name: String,
        refusal: PackRefusal,
    },
    /// A language pack of the user has text that runs from right to left.
    #[error("a language pack of the user has text that runs from right to left")]
    RightToLeft(String),
    /// The settings name a language that is not there.
    #[error("the language of the settings is not installed")]
    UnknownLanguage(String),
    /// The settings name a theme that is not there.
    #[cfg(feature = "desktop")]
    #[error("the theme of the settings is not installed")]
    UnknownTheme(String),
    /// The log cannot be written.
    #[error("the log cannot be written")]
    NoLog,
}

impl Loggable for StartError {}

/// Writes `text` to the standard error output, in one line and with its hidden characters escaped,
/// since a pack or the name of a folder can hold any character.
pub(crate) fn tell(text: &str) {
    // There is no other place to report to when this output is closed.
    let _written = writeln!(io::stderr(), "{}", escaped(text));
}

/// The sentence for the user.
pub(crate) fn text(error: &StartError, translator: &Translator) -> String {
    let with_name =
        |id, value: &str| translator.text_with(id, &Arguments::new().text("name", value));
    match error {
        StartError::Usage(UsageError::Unknown(option)) => {
            with_name(MessageId::new("start-option-unknown"), option)
        }
        StartError::Usage(UsageError::MissingValue(option)) => {
            with_name(MessageId::new("start-option-without-value"), option)
        }
        StartError::Usage(UsageError::TooManyFiles) => translator
            .text(MessageId::new("start-too-many-files"))
            .into_owned(),
        StartError::Locate(error) => {
            let id = match error {
                LocateError::InvalidPath => MessageId::new("start-data-root-invalid"),
                LocateError::NoDefault | _ => MessageId::new("start-data-root-unknown"),
            };
            translator.text(id).into_owned()
        }
        StartError::DataRoot(error) => {
            let folder = error.folder.as_path().to_string_lossy();
            let arguments = Arguments::new().text("folder", &folder);
            translator.text_with(data_root_id(error.problem), &arguments)
        }
        StartError::NotRestored => translator
            .text(MessageId::new("start-not-restored"))
            .into_owned(),
        StartError::Settings(problem) => settings_text(*problem, translator),
        StartError::LanguagePack { name, refusal } => {
            let id = MessageId::new("start-language-pack-refused");
            pack_text(id, name, refusal, translator)
        }
        #[cfg(feature = "desktop")]
        StartError::ThemePack { name, refusal } => {
            let id = MessageId::new("start-theme-refused");
            pack_text(id, name, refusal, translator)
        }
        StartError::RightToLeft(tag) => {
            with_name(MessageId::new("start-language-pack-right-to-left"), tag)
        }
        StartError::UnknownLanguage(tag) => {
            with_name(MessageId::new("start-settings-unknown-language"), tag)
        }
        #[cfg(feature = "desktop")]
        StartError::UnknownTheme(id) => {
            with_name(MessageId::new("start-settings-unknown-theme"), id)
        }
        StartError::NoLog => translator.text(MessageId::new("start-no-log")).into_owned(),
    }
}

fn pack_text(id: MessageId, name: &str, refusal: &PackRefusal, translator: &Translator) -> String {
    let cause = refusal.to_string();
    let arguments = Arguments::new().text("name", name).text("cause", &cause);
    translator.text_with(id, &arguments)
}

fn data_root_id(problem: Problem) -> MessageId {
    match problem {
        Problem::Foreign => MessageId::new("start-data-root-foreign"),
        Problem::InUse => MessageId::new("start-data-root-in-use"),
        Problem::Newer => MessageId::new("start-data-root-newer"),
        Problem::Damaged => MessageId::new("start-data-root-damaged"),
        Problem::Unfinished => MessageId::new("start-data-root-unfinished"),
        Problem::File(FileError::NoSpace) => MessageId::new("start-data-root-no-space"),
        Problem::File(_) | _ => MessageId::new("start-data-root-inaccessible"),
    }
}

fn settings_text(problem: SettingsProblem, translator: &Translator) -> String {
    let id = match problem {
        SettingsProblem::Damaged { line } => {
            let line = Number {
                value: u32::try_from(line).map_or(f64::MAX, f64::from),
                decimals: 0,
            };
            let arguments = Arguments::new().number("line", line);
            return translator.text_with(MessageId::new("start-settings-damaged"), &arguments);
        }
        SettingsProblem::WrongValue { name } => {
            let arguments = Arguments::new().text("name", name);
            return translator.text_with(MessageId::new("start-settings-wrong-value"), &arguments);
        }
        SettingsProblem::Newer => MessageId::new("start-settings-newer"),
        SettingsProblem::Migration { .. } => MessageId::new("start-settings-migration"),
        SettingsProblem::Unreadable(_) | _ => MessageId::new("start-settings-unreadable"),
    };
    translator.text(id).into_owned()
}
