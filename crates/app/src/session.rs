// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What both programs open at the start and keep until the end.

use spwk_data_root::api::DataRoot;
use spwk_data_root::api::Exchanged;
use spwk_data_root::api::ProgramVersion;
use spwk_data_root::api::Section;
use spwk_l10n::api::Languages;
use spwk_l10n::api::SOURCE_LANGUAGE;
use spwk_l10n::api::Translator;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::DataRootPlace;
use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::MessageId;
use spwk_store_settings::api::Settings;
use spwk_store_settings::api::SettingsStore;

use crate::command_line::CommandLine;
use crate::command_line::StartThemes;
use crate::log::event::Event;
use crate::log::logger::Logger;
use crate::start_error;
use crate::start_error::StartError;
use crate::user_packs;

/// The version of both programs.
pub(crate) const VERSION_NAME: &str = env!("CARGO_PKG_VERSION");
pub(crate) const VERSION: ProgramVersion = ProgramVersion::new(VERSION_NAME);

/// The data root in use with everything read from it.
///
/// The fields are dropped in this order: the log is complete before the data root is free again.
#[derive(Debug)]
pub(crate) struct Session {
    pub(crate) log: Logger,
    pub(crate) translator: Translator,
    /// Keeps the data root locked for this process.
    #[cfg_attr(
        not(feature = "desktop"),
        expect(dead_code, reason = "only a window reads more from it")
    )]
    pub(crate) data_root: DataRoot,
}

/// What was read at the start and goes to the window.
#[cfg_attr(
    not(feature = "desktop"),
    expect(dead_code, reason = "only a window uses it")
)]
#[derive(Debug)]
pub(crate) struct Started {
    pub(crate) languages: Languages,
    pub(crate) store: SettingsStore,
    /// The problems of the start, in sentences for the user.
    pub(crate) notices: Vec<String>,
    /// The file of the Project to open.
    pub(crate) project: Option<FileLocation>,
    pub(crate) themes: StartThemes,
}

impl Session {
    /// Opens the data root that `options` and the platform name.
    ///
    /// A problem that leaves the program usable goes to the terminal and into the log.
    pub(crate) fn open(options: CommandLine) -> anyhow::Result<(Self, Started)> {
        let place = spwk_platform_native::api::locate_data_root(options.data_root.as_deref())
            .map_err(StartError::Locate)?;
        let (session, mut started) = Self::open_place(&place)?;
        started.project = options.project.map(FileLocation::new);
        started.themes = options.themes;
        Ok((session, started))
    }

    fn open_place(place: &DataRootPlace) -> anyhow::Result<(Self, Started)> {
        let data_root = DataRoot::open(&NativeFileService, &place.folder, VERSION)
            .map_err(StartError::DataRoot)?;
        let mut problems = Vec::new();
        let exchanged = data_root.exchanged();
        if exchanged == Exchanged::Failed {
            problems.push(StartError::NotRestored);
        }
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
        let user_packs = user_packs::languages(&data_root, &mut problems);
        let languages = Languages::with_user_packs(user_packs)?;
        let translator = translator(&languages, store.settings(), &mut problems)?;
        let session = Self {
            log,
            translator,
            data_root,
        };
        let restored = (exchanged == Exchanged::Done).then(|| {
            let text = session.translator.text(MessageId::new("start-restored"));
            text.into_owned()
        });
        let notices = problems.iter().map(|problem| session.report(problem));
        let notices = restored.into_iter().chain(notices);
        let started = Started {
            languages,
            store,
            notices: notices.collect(),
            project: None,
            themes: StartThemes::default(),
        };
        Ok((session, started))
    }

    /// Tells the terminal and the log about a problem that leaves the program usable, and returns
    /// the sentence for the user.
    pub(crate) fn report(&self, problem: &StartError) -> String {
        let text = start_error::text(problem, &self.translator);
        start_error::tell(&text);
        let event = Event::warning("app", "started with a problem");
        self.log.record(event.with_cause(problem));
        text
    }
}

/// The language of the settings, or English when they name none that is there.
fn translator(
    languages: &Languages,
    settings: &Settings,
    problems: &mut Vec<StartError>,
) -> anyhow::Result<Translator> {
    if let Some(tag) = &settings.language {
        if let Ok(translator) = Translator::new(languages, tag) {
            return Ok(translator);
        }
        problems.push(StartError::UnknownLanguage(tag.clone()));
    }
    Ok(Translator::new(languages, SOURCE_LANGUAGE)?)
}

/// The language of messages before the settings are read.
pub(crate) fn default_translator() -> anyhow::Result<Translator> {
    let languages = Languages::bundled()?;
    Ok(Translator::new(&languages, SOURCE_LANGUAGE)?)
}

#[cfg(test)]
mod tests {
    use std::fs;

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
        let (first, _) = Session::open_place(&place).unwrap();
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
            ..Settings::default()
        };
        store.save(&NativeFileService, settings.clone()).unwrap();
        drop(first);
        let (second, _) = Session::open_place(&place).unwrap();
        assert_eq!(second.translator.tag(), "de-DE");
        let (store, problems) = SettingsStore::load(&NativeFileService, settings_folder);
        assert_eq!(problems, []);
        assert_eq!(store.settings(), &settings);
    }

    #[test]
    fn an_unknown_language_is_reported_and_replaced() {
        let settings = Settings {
            language: Some("tlh".to_owned()),
            ..Settings::default()
        };
        let languages = Languages::bundled().unwrap();
        let mut problems = Vec::new();
        let translator = translator(&languages, &settings, &mut problems).unwrap();
        assert_eq!(translator.tag(), "en-GB");
        assert_eq!(problems, [StartError::UnknownLanguage("tlh".to_owned())]);
    }

    fn write_pack(place: &DataRootPlace, folder: &str, tag: &str, messages: &str) {
        let pre_release = place.folder.join("pre-releases").join(VERSION_NAME);
        let folder = pre_release.join("languages").join(folder);
        let manifest = format!(
            "tag = \"{tag}\"\nnative-name = \"Nederlands\"\nenglish-name = \"Dutch\"\n\
             version = \"1.0.0\"\nlicence = \"GPL-3.0-or-later\"\n[formats]\n\
             decimal-separator = \",\"\ngroup-separator = \".\"\ndate = \"dd-MM-yyyy\"\n"
        );
        fs::create_dir_all(folder.as_path()).unwrap();
        fs::write(folder.join("language.toml").as_path(), manifest).unwrap();
        fs::write(folder.join("workbench.ftl").as_path(), messages).unwrap();
    }

    #[test]
    fn packs_of_the_user_are_offered_or_refused_with_their_reason() {
        let folder = TestFolder::new();
        let place = place(&folder);
        drop(Session::open_place(&place).unwrap());
        write_pack(&place, "nl-NL", "nl-NL", "menu-file = Bestand\n");
        write_pack(&place, "dutch", "nl-NL", "");
        write_pack(&place, "nl-BE", "nl-BE", "menu-file = { $x\n");
        write_pack(&place, "he-IL", "he-IL", "menu-file = \u{5d0}\n");
        let (_, started) = Session::open_place(&place).unwrap();
        let dutch = Translator::new(&started.languages, "nl-NL").unwrap();
        assert_eq!(dutch.text(MessageId::new("menu-file")), "Bestand");
        assert_eq!(dutch.text(MessageId::new("dialog-close")), "Close");
        let [name, content, direction] = &started.notices[..] else {
            panic!("{:?}", started.notices);
        };
        assert!(name.contains("dutch") && name.contains("must be called nl-NL"));
        assert!(direction.contains("he-IL") && direction.contains("right to left"));
        assert!(content.contains("nl-BE") && content.contains("workbench.ftl:1:"));
    }
}
