// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Translates between the settings file and what the window lets the user choose.

use spwk_store_settings::api::Settings;
use spwk_store_settings::api::SettingsProblem;
use spwk_ui::api::Preferences;
use spwk_ui::api::UiScale;

const SCALE: &str = "scale";

/// The preferences in `settings`; a scale out of range gives a problem and the normal size.
pub(crate) fn to_preferences(settings: &Settings) -> (Preferences, Option<SettingsProblem>) {
    let scale = settings.scale.map(UiScale::from_percent);
    let problem = (scale == Some(None)).then_some(SettingsProblem::WrongValue { name: SCALE });
    let preferences = Preferences {
        language: settings.language.clone(),
        theme: settings.theme.clone(),
        scale: scale.flatten().unwrap_or_default(),
        shortcuts: settings.shortcuts.clone(),
    };
    (preferences, problem)
}

/// The settings that keep `preferences`; the normal size is left to the program.
pub(crate) fn to_settings(preferences: &Preferences) -> Settings {
    let scale = Some(preferences.scale).filter(|scale| *scale != UiScale::default());
    Settings {
        language: preferences.language.clone(),
        theme: preferences.theme.clone(),
        scale: scale.map(|scale| scale.percent().into()),
        shortcuts: preferences.shortcuts.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_the_way_through_the_window() {
        let shortcuts = [
            ("quit".to_owned(), None),
            ("settings".to_owned(), "F5".parse().ok()),
        ];
        let settings = Settings {
            language: Some("de-DE".to_owned()),
            theme: Some("dark".to_owned()),
            scale: Some(125),
            shortcuts: shortcuts.into(),
        };
        let (preferences, problem) = to_preferences(&settings);
        assert_eq!(problem, None);
        assert_eq!(to_settings(&preferences), settings);
    }

    #[test]
    fn a_scale_out_of_range_is_a_problem() {
        let settings = Settings {
            scale: Some(300),
            ..Settings::default()
        };
        let (preferences, problem) = to_preferences(&settings);
        assert_eq!(preferences, Preferences::default());
        assert_eq!(problem, Some(SettingsProblem::WrongValue { name: "scale" }));
    }
}
