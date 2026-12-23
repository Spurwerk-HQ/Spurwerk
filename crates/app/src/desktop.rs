// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The program with a window.

use crate::session::Session;
use crate::start_error::StartError;

const DEFAULT_THEME: &str = "dark";

/// Opens the main window in the look the user chose and runs it until the user closes it.
pub(crate) fn run(session: &Session) -> anyhow::Result<()> {
    if let Some(problem) = check_theme(session.settings.theme.as_deref()) {
        session.report(&problem);
    }
    Ok(spwk_ui::api::run(spwk_theme::api::dark()?)?)
}

/// Whether the theme of the settings is missing, so that Dark takes its place.
fn check_theme(id: Option<&str>) -> Option<StartError> {
    let unknown = id.filter(|id| *id != DEFAULT_THEME)?;
    Some(StartError::UnknownTheme(unknown.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_that_is_not_there_is_reported() {
        assert_eq!(check_theme(None), None);
        assert_eq!(check_theme(Some("dark")), None);
        let unknown = StartError::UnknownTheme("neon".to_owned());
        assert_eq!(check_theme(Some("neon")), Some(unknown));
    }
}
