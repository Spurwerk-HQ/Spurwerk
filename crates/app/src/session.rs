// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What both programs open at the start and keep until the end.

use std::sync::Arc;

use spwk_data_root::api::DataRoot;
use spwk_data_root::api::ProgramVersion;
use spwk_data_root::api::Section;
use spwk_l10n::api::Pack;
use spwk_l10n::api::Translator;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::DataRootPlace;
use spwk_store_settings::api::Settings;
use spwk_store_settings::api::SettingsStore;

use crate::command_line::CommandLine;
use crate::log::event::Event;
use crate::log::logger::Logger;
use crate::start_error;
use crate::start_error::StartError;

/// The version of both programs.
pub(crate) const VERSION_NAME: &str = env!("CARGO_PKG_VERSION");
const VERSION: ProgramVersion = ProgramVersion::new(VERSION_NAME);
const DEFAULT_LANGUAGE: &str = "en-GB";

/// The data root in use with everything read from it.
///
/// The fields are dropped in this order: the log is complete before the data root is free again.
#[derive(Debug)]
pub(crate) struct Session {
    pub(crate) log: Logger,
    pub(crate) translator: Translator,
    #[cfg(feature = "desktop")]
    pub(crate) settings: Settings,
    _data_root: DataRoot,
}

impl Session {
    /// Opens the data root that `options` and the platform name.
    ///
    /// A problem that leaves the program usable goes to the terminal and into the log.
    pub(crate) fn open(options: &CommandLine) -> anyhow::Result<Self> {
        let place = spwk_platform_native::api::locate_data_root(options.data_root.as_deref())
            .map_err(StartError::Locate)?;
        Self::open_place(&place)
    }

    fn open_place(place: &DataRootPlace) -> anyhow::Result<Self> {
        let packs = spwk_l10n::api::bundled_packs()?;
        let data_root = DataRoot::open(&NativeFileService, &place.folder, VERSION)
            .map_err(StartError::DataRoot)?;
        let mut problems = Vec::new();
        let folder = data_root
            .section(Section::Logs)
            .map_err(StartError::DataRoot)?;
        let log = Logger::start(folder).unwrap_or_else(|_| {
            problems.push(StartError::NoLog);
            Logger::silent()
        });
        log.record(Event::info("app", "started").with_word("version", VERSION_NAME));
        if let Some(replaced) = &place.replaced {
            let recorded = spwk_data_root::api::record_override(
                &NativeFileService,
                replaced,
                &place.folder,
                VERSION,
            );
            problems.extend(recorded.err().map(StartError::DataRoot));
        }
        let folder = data_root
            .section(Section::Settings)
            .map_err(StartError::DataRoot)?;
        let (store, unread) = SettingsStore::load(&NativeFileService, folder);
        problems.extend(unread.into_iter().map(StartError::Settings));
        let translator = translator(&packs, store.settings(), &mut problems)?;
        let session = Self {
            log,
            translator,
            #[cfg(feature = "desktop")]
            settings: store.settings().clone(),
            _data_root: data_root,
        };
        for problem in &problems {
            session.report(problem);
        }
        Ok(session)
    }

    /// Tells the user and the log about a problem that leaves the program usable.
    pub(crate) fn report(&self, problem: &StartError) {
        start_error::tell(&start_error::text(problem, &self.translator));
        let event = Event::warning("app", "started with a problem");
        self.log.record(event.with_cause(problem));
    }
}

/// The language of the settings, or English when they name none that is there.
fn translator(
    packs: &[Arc<Pack>],
    settings: &Settings,
    problems: &mut Vec<StartError>,
) -> anyhow::Result<Translator> {
    if let Some(tag) = &settings.language {
        if let Ok(translator) = Translator::new(packs, tag) {
            return Ok(translator);
        }
        problems.push(StartError::UnknownLanguage(tag.clone()));
    }
    Ok(Translator::new(packs, DEFAULT_LANGUAGE)?)
}

/// The language of messages before the settings are read.
pub(crate) fn default_translator() -> anyhow::Result<Translator> {
    let packs = spwk_l10n::api::bundled_packs()?;
    Ok(Translator::new(&packs, DEFAULT_LANGUAGE)?)
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::TestFolder;

    use super::*;

    fn place(folder: &TestFolder) -> DataRootPlace {
        DataRootPlace {
            folder: folder.location("root"),
            replaced: None,
        }
    }

    #[test]
    fn the_language_and_the_theme_return_after_a_restart() {
        let folder = TestFolder::new();
        let place = place(&folder);
        let first = Session::open_place(&place).unwrap();
        assert_eq!(first.translator.tag(), "en-GB");
        let settings_folder = place
            .folder
            .join("pre-releases")
            .join(VERSION_NAME)
            .join("settings");
        let (mut store, _) = SettingsStore::load(&NativeFileService, settings_folder.clone());
        let settings = Settings {
            language: Some("de-DE".to_owned()),
            theme: Some("dark".to_owned()),
        };
        store.save(&NativeFileService, settings.clone()).unwrap();
        drop(first);
        let second = Session::open_place(&place).unwrap();
        assert_eq!(second.translator.tag(), "de-DE");
        let (store, problems) = SettingsStore::load(&NativeFileService, settings_folder);
        assert_eq!(problems, []);
        assert_eq!(store.settings(), &settings);
    }

    #[test]
    fn an_unknown_language_is_reported_and_replaced() {
        let settings = Settings {
            language: Some("tlh".to_owned()),
            theme: None,
        };
        let packs = spwk_l10n::api::bundled_packs().unwrap();
        let mut problems = Vec::new();
        let translator = translator(&packs, &settings, &mut problems).unwrap();
        assert_eq!(translator.tag(), "en-GB");
        assert_eq!(problems, [StartError::UnknownLanguage("tlh".to_owned())]);
    }
}
