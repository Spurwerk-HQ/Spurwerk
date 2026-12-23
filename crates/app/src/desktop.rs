// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The program with a window.

use std::thread;

use spwk_platform_native::api::NativeFileService;
use spwk_theme::api::InstalledTheme;
use spwk_ui::api::Setup;

use crate::preference_map;
use crate::session::Session;
use crate::session::Started;
use crate::settings_writer::SettingsWriter;
use crate::start_error::StartError;
use crate::workspaces;

/// Opens the main window as the user set it up and runs it until the user closes it.
pub(crate) fn run(session: &Session, started: Started) -> anyhow::Result<()> {
    let Started {
        languages,
        store,
        mut notices,
    } = started;
    let theme = spwk_theme::api::default_theme()?;
    let (preferences, problem) = preference_map::to_preferences(store.settings());
    let unknown = unknown_theme(preferences.theme.as_deref(), &theme);
    let problems = problem.map(StartError::Settings).into_iter().chain(unknown);
    notices.extend(problems.map(|problem| session.report(&problem)));

    thread::scope(|scope| {
        let writer = SettingsWriter::start(scope, &NativeFileService, store, &session.log)?;
        Ok(spwk_ui::api::run(Setup {
            languages,
            themes: (theme, Vec::new()),
            workspaces: (workspaces::FIRST, workspaces::others()),
            preferences,
            notices,
            store: Box::new(writer),
        })?)
    })
}

/// Whether the theme of the settings is missing, so that the default one takes its place.
fn unknown_theme(id: Option<&str>, default: &InstalledTheme) -> Option<StartError> {
    let unknown = id.filter(|id| *id != default.id())?;
    Some(StartError::UnknownTheme(unknown.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_that_is_not_there_is_reported() {
        let dark = spwk_theme::api::default_theme().unwrap();
        assert_eq!(unknown_theme(None, &dark), None);
        assert_eq!(unknown_theme(Some("dark"), &dark), None);
        let unknown = StartError::UnknownTheme("neon".to_owned());
        assert_eq!(unknown_theme(Some("neon"), &dark), Some(unknown));
    }
}
