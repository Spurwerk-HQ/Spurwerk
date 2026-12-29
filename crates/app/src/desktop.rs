// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The program with a window.

use std::sync::Arc;
use std::sync::mpsc;

use spwk_format_project::api::ProjectFile;
use spwk_platform_native::api::FileDialogs;
use spwk_platform_native::api::NativeFileOpener;
use spwk_platform_native::api::NativeFileService;
use spwk_platform_native::api::NativeLook;
use spwk_ports_platform::api::FileQuestion;
use spwk_theme::api::InstalledTheme;
use spwk_ui::api::ProjectDesk;
use spwk_ui::api::ProjectRequest;
use spwk_ui::api::Setup;

use crate::disk_places::DiskPlaces;
use crate::file_chooser_thread::FileChooserThread;
use crate::guide_opener::GuideOpener;
use crate::log::event::Event;
use crate::model_thread::ModelThread;
use crate::operation;
use crate::platform_looks::LookFollower;
use crate::preference_map;
use crate::record_writer::RecordWriter;
use crate::session::Session;
use crate::session::Started;
use crate::session::VERSION_NAME;
use crate::session_end;
use crate::session_end::WindowsEnd;
use crate::settings_writer::SettingsWriter;
use crate::start_error::StartError;
use crate::system_clock::SystemClock;
use crate::user_packs;
use crate::workspaces;
#[cfg(target_os = "linux")]
use crate::x11_check::has_x11;

/// Opens the main window as the user set it up and runs it until the user closes it.
pub(crate) fn run(session: &Session, started: Started) -> anyhow::Result<()> {
    let Started {
        languages,
        store,
        mut notices,
        project,
    } = started;
    let mut looks = LookFollower::start(&NativeLook)?;
    let theme = spwk_theme::api::default_theme()?;
    let (preferences, problem) = preference_map::to_preferences(store.settings());
    let mut problems: Vec<_> = problem.map(StartError::Settings).into_iter().collect();
    let mut other_themes = spwk_theme::api::bundled_themes(&theme)?;
    let user_themes = user_packs::themes(&session.data_root, &theme, &other_themes, &mut problems);
    other_themes.extend(user_themes);
    let mut themes = std::iter::once(&theme).chain(&other_themes);
    problems.extend(unknown_theme(preferences.theme.as_deref(), &mut themes));
    notices.extend(problems.iter().map(|problem| session.report(problem)));

    let guide = spwk_platform_native::api::locate_guide();
    let guide = GuideOpener::new(guide, &NativeFileOpener);
    let documents = spwk_platform_native::api::locate_documents();
    looks.wait_for_first();
    operation::run(SystemClock::new(), Vec::new(), |scope, operation| {
        let writer = SettingsWriter::start(scope, &NativeFileService, store, &session.log)?;
        let records = RecordWriter::start(scope, &NativeFileService, &session.log)?;
        let storage = Box::new(ProjectFile::new(VERSION_NAME));
        let mut desk = ModelThread::start(scope, &NativeFileService, storage, &session.log)?;
        if let Some(project) = project {
            desk.ask(ProjectRequest::Open(project));
        }
        for refusal in &operation.refused {
            session.log.record(stop_priority_refused(refusal));
        }
        let _system_end =
            session_end::watch(operation.trigger.clone(), operation.runtime.layout())?;
        let last_stop = WindowsEnd::new(operation.trigger.clone(), operation.runtime.layout());
        let (window, opened) = mpsc::channel();
        let chooser = FileChooserThread::start(opened)?;
        let setup = Setup {
            languages,
            themes: (theme, other_themes),
            workspaces: (workspaces::FIRST, workspaces::others()),
            preferences,
            notices,
            store: Box::new(writer),
            desk: Box::new(desk),
            operation: Box::new(operation.runtime),
            messages: Box::new(operation.messages),
            records: Box::new(records),
            stop: Box::new(operation.stop),
            stop_trigger: Arc::new(operation.trigger),
            last_stop: Box::new(last_stop),
            supervision: Box::new(operation.windows),
            chooser: Box::new(chooser),
            places: Box::new(DiskPlaces::new(&NativeFileService, documents)),
            menu_bar: spwk_platform_native::api::native_menu_bar(),
            guide: Box::new(guide),
            looks: Box::new(looks),
            has_x11,
        };
        let outcome = spwk_ui::api::run(setup, move |main| {
            let dialogs = FileDialogs::new(main);
            // Without the thread the chooser says that there are no dialogs.
            let _received = window.send(move |question: &FileQuestion| dialogs.choose(question));
        });
        drop(operation.end);
        Ok(outcome?)
    })?
}

/// The emergency stop runs then at normal priority, like the rest of the program.
fn stop_priority_refused(refusal: &thread_priority::Error) -> Event {
    Event::warning("emergency-stop", "a thread runs at normal priority").with_cause(refusal)
}

#[cfg(not(target_os = "linux"))]
const fn has_x11() -> bool {
    false
}

/// Whether the theme of the settings is missing, so that the default one takes its place.
fn unknown_theme<'a>(
    id: Option<&str>,
    themes: &mut impl Iterator<Item = &'a InstalledTheme>,
) -> Option<StartError> {
    let id = id?;
    let is_there = themes.any(|theme| theme.id() == id);
    (!is_there).then(|| StartError::UnknownTheme(id.to_owned()))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use spwk_data_root::api::DataRoot;
    use spwk_data_root::api::ProgramVersion;
    use spwk_data_root::api::Section;
    use spwk_testkit::api::TestFolder;

    use super::*;
    use crate::session;
    use crate::start_error;

    #[test]
    fn a_theme_that_is_not_there_is_reported() {
        let dark = spwk_theme::api::default_theme().unwrap();
        let unknown = |id| unknown_theme(id, &mut [&dark].into_iter());
        assert_eq!(unknown(None), None);
        assert_eq!(unknown(Some("dark")), None);
        let neon = StartError::UnknownTheme("neon".to_owned());
        assert_eq!(unknown(Some("neon")), Some(neon));
    }

    #[test]
    fn a_refused_priority_goes_into_the_log_as_a_warning() {
        let line = stop_priority_refused(&thread_priority::Error::OS(13)).line();
        let warning = " WARNING emergency-stop: a thread runs at normal priority cause=";
        assert!(line.contains(warning), "{line}");
    }

    #[test]
    fn themes_of_the_user_are_offered_or_refused_with_their_reason() {
        let folder = TestFolder::new();
        let version = ProgramVersion::new("1.0.0");
        let data_root = DataRoot::open(&NativeFileService, &folder.location(""), version).unwrap();
        let place = data_root.section(Section::Themes).unwrap();
        for (name, id, tokens) in [
            ("light", "light", ""),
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
        let bundled = spwk_theme::api::bundled_themes(&dark).unwrap();
        let themes = user_packs::themes(&data_root, &dark, &bundled, &mut problems);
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
            "The theme light is not used: another theme has the ID `light`",
        ];
        assert_eq!(texts, expected);
    }
}
