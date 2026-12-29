// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Translates between the settings file and what the window lets the user choose.

use spwk_store_settings::api::Settings;
use spwk_store_settings::api::SettingsProblem;
use spwk_ui::api::DisplayPath;
use spwk_ui::api::FloatingNotice;
use spwk_ui::api::Preferences;
use spwk_ui::api::UiScale;
use spwk_ui::api::Workspace;

use crate::arrangement_map;

const SCALE: &str = "scale";

/// The preferences in `settings`; a scale out of range gives a problem and the normal size.
pub(crate) fn to_preferences(settings: &Settings) -> (Preferences, Option<SettingsProblem>) {
    let scale = settings.scale.map(UiScale::from_percent);
    let problem = (scale == Some(None)).then_some(SettingsProblem::WrongValue { name: SCALE });
    let arrangements = Workspace::ALL.into_iter().filter_map(|workspace| {
        let stored = settings
            .arrangements
            .get(workspace.descriptor().id.as_str())?;
        Some((workspace, arrangement_map::to_arrangement(stored)))
    });
    let preferences = Preferences {
        language: settings.language.clone(),
        control_size: settings.control_size,
        theme: settings.theme.clone(),
        theme_mode: settings.theme_mode,
        scale: scale.flatten().unwrap_or_default(),
        shortcuts: settings.shortcuts.clone(),
        window: settings.window.map(arrangement_map::to_place),
        full_screen: settings.full_screen.map(arrangement_map::to_monitor),
        arrangements: arrangements.collect(),
        floating_notice: match settings.floating_notice {
            Some(false) => FloatingNotice::Unwanted,
            Some(true) | None => FloatingNotice::Wanted,
        },
        display: match settings.xwayland {
            Some(true) => DisplayPath::XWayland,
            Some(false) | None => DisplayPath::Native,
        },
    };
    (preferences, problem)
}

/// The settings that keep `preferences`; the normal size is left to the program.
pub(crate) fn to_settings(preferences: &Preferences) -> Settings {
    let scale = Some(preferences.scale).filter(|scale| *scale != UiScale::default());
    let arrangements = preferences.arrangements.iter();
    let arrangements = arrangements.map(|(workspace, arrangement)| {
        let id = workspace.descriptor().id.as_str().to_owned();
        (id, arrangement_map::from_arrangement(arrangement))
    });
    Settings {
        language: preferences.language.clone(),
        control_size: preferences.control_size,
        theme: preferences.theme.clone(),
        theme_mode: preferences.theme_mode,
        scale: scale.map(|scale| scale.percent().into()),
        shortcuts: preferences.shortcuts.clone(),
        window: preferences.window.map(arrangement_map::from_place),
        full_screen: preferences.full_screen.map(arrangement_map::from_monitor),
        arrangements: arrangements.collect(),
        floating_notice: match preferences.floating_notice {
            FloatingNotice::Wanted => None,
            FloatingNotice::Unwanted => Some(false),
        },
        xwayland: match preferences.display {
            DisplayPath::Native => None,
            DisplayPath::XWayland => Some(true),
        },
    }
}

#[cfg(test)]
mod tests {
    use spwk_ports_platform::api::ProfileChoice;
    use spwk_store_settings::api::StoredArrangement;
    use spwk_store_settings::api::StoredMonitor;
    use spwk_store_settings::api::StoredPlace;

    use super::*;

    #[test]
    fn settings_survive_the_way_through_the_window() {
        let shortcuts = [
            ("quit".to_owned(), None),
            ("settings".to_owned(), "F5".parse().ok()),
        ];
        let settings = Settings {
            language: Some("de-DE".to_owned()),
            theme: Some("own".to_owned()),
            theme_mode: ProfileChoice::DarkContrast,
            control_size: spwk_ports_platform::api::ControlSize::Compact,
            scale: Some(125),
            shortcuts: shortcuts.into(),
            window: Some(StoredPlace {
                position: Some([10.0, 20.0]),
                size: [1000.0, 700.0],
                scale: 1.0,
            }),
            full_screen: Some(StoredMonitor {
                index: 0,
                size: [2560.0, 1440.0],
                refresh_rate: None,
            }),
            arrangements: [("workspace.build".to_owned(), StoredArrangement::default())].into(),
            floating_notice: Some(false),
            xwayland: Some(true),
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
