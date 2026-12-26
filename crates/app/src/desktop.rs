// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The program with a window.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::thread;
use std::time::SystemTime;

use spwk_data_root::api::Section;
use spwk_document::api::Date;
use spwk_format_project::api::ProjectFile;
use spwk_platform_native::api::NativeFileService;
use spwk_platform_native::api::NativeLook;
use spwk_platform_native::api::NativeOpener;
use spwk_theme::api::InstalledTheme;
use spwk_ui::api::Ending;
use spwk_ui::api::LookPreferences;
use spwk_ui::api::ProjectDesk;
use spwk_ui::api::ProjectRequest;
use spwk_ui::api::Setup;

use crate::backup_keeper::BackupKeeper;
use crate::backup_work::BackupPlaces;
use crate::collection_keeper::CollectionFolders;
use crate::command_line::StartThemes;
use crate::disk_places::DiskPlaces;
use crate::exporters::Exporters;
use crate::file_chooser_thread::FileChooserThread;
use crate::importers::Importers;
use crate::list_importers::ListImporters;
use crate::model_thread::Folders;
use crate::model_thread::Formats;
use crate::model_thread::ModelThread;
use crate::pack_keeper::PackKeeper;
use crate::pack_work::PackPlaces;
use crate::platform_looks::LookFollower;
use crate::preference_map;
use crate::removal_keeper::RemovalKeeper;
use crate::session::Session;
use crate::session::Started;
use crate::session::VERSION_NAME;
use crate::settings_writer::SettingsWriter;
use crate::start_error::StartError;
use crate::system_browser::SystemBrowser;
use crate::user_packs;
use crate::utc_time;
use crate::vehicle_importers::VehicleImporters;
use crate::workspaces;
#[cfg(target_os = "linux")]
use crate::x11_check::has_x11;

/// Opens the main window as the user set it up and runs it until the user closes it.
pub(crate) fn run(session: &Session, started: Started) -> anyhow::Result<Ending> {
    let Started {
        languages,
        store,
        mut notices,
        project,
        themes: start_themes,
    } = started;
    let mut looks = LookFollower::start(&NativeLook)?;
    let theme = spwk_theme::api::default_theme()?;
    let mut other_themes = spwk_theme::api::bundled_themes(&theme)?;
    let (mut preferences, wrong_values) = preference_map::to_preferences(store.settings());
    if start_themes == StartThemes::Default {
        forget_themes(&mut preferences.look);
    }
    let mut problems: Vec<_> = wrong_values.into_iter().map(StartError::Settings).collect();
    let user_themes = user_packs::themes(&session.data_root, &theme, &other_themes, &mut problems);
    let bundled = Arc::new((theme.clone(), other_themes.clone()));
    other_themes.extend(user_themes);
    let themes = std::iter::once(&theme).chain(&other_themes);
    let look = &preferences.look;
    let chosen = [&look.theme, &look.light_theme, &look.dark_theme];
    problems.extend(unknown_themes(chosen, &themes));
    let mut folder = |section| {
        let folder = session.data_root.section(section);
        let folder = folder.map_err(|error| problems.push(StartError::DataRoot(error)));
        folder.ok()
    };
    let folders = Folders {
        catalogue: folder(Section::Catalogue),
        prices: folder(Section::Prices),
        shipped: spwk_platform_native::api::locate_catalogue(),
        versions: folder(Section::Autosave),
        collection: CollectionFolders {
            file: folder(Section::Collection),
            versions: folder(Section::CollectionVersions),
        },
    };
    let packs = PackKeeper::start(PackPlaces {
        themes: folder(Section::Themes),
        languages: folder(Section::Languages),
        fonts: spwk_platform_native::api::locate_fonts(),
        bundled,
    });
    let (backups, unusable) = BackupPlaces::new(&session.data_root, VERSION_NAME);
    problems.extend(unusable.into_iter().map(StartError::DataRoot));
    notices.extend(problems.iter().map(|problem| session.report(problem)));

    let guide = spwk_platform_native::api::locate_guide();
    let browser = SystemBrowser::new(guide, &NativeOpener);
    let documents = spwk_platform_native::api::locate_documents();
    looks.wait_for_first();
    thread::scope(|scope| {
        let writer = SettingsWriter::start(scope, &NativeFileService, store, &session.log)?;
        let formats = Formats {
            storage: Box::new(ProjectFile::new(VERSION_NAME)),
            exporters: Exporters::built_in(&languages),
            importers: Importers::built_in(),
            lists: ListImporters::built_in(),
            vehicles: VehicleImporters::built_in(),
        };
        let exporters = formats.exporters.descriptors();
        let importers = formats.importers.of_articles();
        let layout_importers = formats.importers.of_layouts();
        let list_importers = formats.lists.descriptors();
        let vehicle_importers = formats.vehicles.descriptors();
        let files = &NativeFileService;
        let mut desk = ModelThread::start(scope, files, formats, folders, &session.log)?;
        desk.ask(ProjectRequest::Autosave(preferences.autosave));
        if let Some(project) = project {
            desk.ask(ProjectRequest::Open(project));
        }
        let (chooser, connect) = FileChooserThread::for_platform()?;
        let setup = Setup {
            languages,
            themes: (theme, other_themes),
            workspaces: (workspaces::FIRST, workspaces::others()),
            preferences,
            notices,
            store: Box::new(writer),
            desk: Box::new(desk),
            packs: Box::new(packs),
            backups: Box::new(BackupKeeper::new(backups)),
            removal: Box::new(RemovalKeeper::new(session.data_root.kept_data())),
            chooser: Box::new(chooser),
            places: Box::new(DiskPlaces::new(&NativeFileService, documents)),
            exporters,
            importers,
            layout_importers,
            list_importers,
            vehicle_importers,
            today,
            browser: Box::new(browser),
            looks: Box::new(looks),
            menu_bar: spwk_platform_native::api::native_menu_bar(),
            has_x11,
        };
        Ok(spwk_ui::api::run(setup, connect)?)
    })
}

/// The day in UTC, since the platform services tell no time zone.
pub(crate) fn today() -> Option<Date> {
    utc_time::date(SystemTime::now())
}

#[cfg(not(target_os = "linux"))]
const fn has_x11() -> bool {
    false
}

/// Puts the bundled themes in the place of the chosen ones and keeps how the look follows the
/// platform.
fn forget_themes(look: &mut LookPreferences) {
    look.theme = None;
    look.light_theme = None;
    look.dark_theme = None;
}

/// The themes of the settings that are missing, so that others take their place.
fn unknown_themes<'a>(
    chosen: [&Option<String>; 3],
    themes: &(impl Iterator<Item = &'a InstalledTheme> + Clone),
) -> Vec<StartError> {
    let is_missing = |id: &&String| !themes.clone().any(|theme| theme.id() == *id);
    let missing: BTreeSet<_> = chosen.into_iter().flatten().filter(is_missing).collect();
    let missing = missing.into_iter().cloned();
    missing.map(StartError::UnknownTheme).collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use spwk_data_root::api::DataRoot;
    use spwk_data_root::api::ProgramVersion;
    use spwk_testkit::api::TestFolder;
    use spwk_ui::api::Motion;

    use super::*;
    use crate::session;
    use crate::start_error;

    #[test]
    fn a_start_without_the_chosen_themes_keeps_the_rest_of_the_look() {
        let id = Some("neon".to_owned());
        let mut look = LookPreferences {
            theme: id.clone(),
            light_theme: id.clone(),
            dark_theme: id,
            motion: Motion::Reduced,
            ..LookPreferences::default()
        };
        forget_themes(&mut look);
        let expected = LookPreferences {
            motion: Motion::Reduced,
            ..LookPreferences::default()
        };
        assert_eq!(look, expected);
    }

    #[test]
    fn a_theme_that_is_not_there_is_reported() {
        let dark = spwk_theme::api::default_theme().unwrap();
        let [known, neon] = ["dark", "neon"].map(|id| Some(id.to_owned()));
        let unknown = |chosen| unknown_themes(chosen, &[&dark].into_iter());
        assert_eq!(unknown([&None, &known, &None]), []);
        let expected = [StartError::UnknownTheme("neon".to_owned())];
        assert_eq!(unknown([&neon, &known, &neon]), expected);
    }

    #[test]
    fn themes_of_the_user_are_offered_or_refused_with_their_reason() {
        let folder = TestFolder::new();
        let version = ProgramVersion::new("1.0.0");
        let data_root = DataRoot::open(&NativeFileService, &folder.location(""), version).unwrap();
        let place = data_root.section(Section::Themes).unwrap();
        for (name, id, tokens) in [
            ("night", "night", "[surface]\nwindow = \"#000000\"\n"),
            ("typo", "typo", "[surface]\nwindos = \"#000000\"\n"),
            ("other", "night", ""),
        ] {
            let manifest = format!(
                "schema = 1\nid = \"{id}\"\nversion = \"1.0.0\"\nmode = \"dark\"\n\
                 author = \"Someone\"\nlicence = \"MIT\"\n[name]\nen-GB = \"Night\"\n"
            );
            let theme = place.join(name);
            fs::create_dir(theme.as_path()).unwrap();
            fs::write(theme.join("theme.toml").as_path(), manifest).unwrap();
            fs::write(theme.join("colours.toml").as_path(), tokens).unwrap();
        }
        let dark = spwk_theme::api::default_theme().unwrap();
        let mut problems = Vec::new();
        let themes = user_packs::themes(&data_root, &dark, &[], &mut problems);
        let ids: Vec<_> = themes.iter().map(InstalledTheme::id).collect();
        assert_eq!(ids, ["night"]);
        let translator = session::default_translator().unwrap();
        let texts = problems
            .iter()
            .map(|one| start_error::text(one, &translator));
        let texts: Vec<_> = texts.collect();
        let expected = [
            "The theme other is not used: the folder must be called night",
            "The theme typo is not used: colours.toml:2: there is no token `surface.windos`",
        ];
        assert_eq!(texts, expected);
    }
}
