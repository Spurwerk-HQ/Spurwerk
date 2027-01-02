// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Translates between the settings file and what the window lets the user choose.

use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::LengthUnit;
use spwk_store_settings::api::Settings;
use spwk_store_settings::api::SettingsProblem;
use spwk_ui::api::Autosave;
use spwk_ui::api::AutosaveInterval;
use spwk_ui::api::AutosaveSwitch;
use spwk_ui::api::DisplayPath;
use spwk_ui::api::FloatingNotice;
use spwk_ui::api::Following;
use spwk_ui::api::LookPreferences;
use spwk_ui::api::Motion;
use spwk_ui::api::PreReleaseQuestion;
use spwk_ui::api::Preferences;
use spwk_ui::api::RecentProjects;
use spwk_ui::api::UiScale;
use spwk_ui::api::VersionCount;
use spwk_ui::api::Wheel;
use spwk_ui::api::Workspace;

use crate::arrangement_map;

const SCALE: &str = "scale";
const LENGTHS: &str = "lengths";
const AUTOSAVE_MINUTES: &str = "autosave-minutes";
const AUTOSAVE_VERSIONS: &str = "autosave-versions";

/// The units of lengths by their ID in the settings.
const LENGTH_UNITS: [(&str, LengthUnit); 4] = [
    ("mm", LengthUnit::Millimetres),
    ("cm", LengthUnit::Centimetres),
    ("in", LengthUnit::Inches),
    ("in-fraction", LengthUnit::InchFractions),
];

/// The preferences in `settings`; each value out of range gives a problem and its default.
pub(crate) fn to_preferences(settings: &Settings) -> (Preferences, Vec<SettingsProblem>) {
    let scale = settings.scale.map(UiScale::from_percent);
    let lengths = settings.lengths.as_deref().map(|id| {
        let mut units = LENGTH_UNITS.iter();
        units.find(|(known, _)| *known == id).map(|(_, unit)| *unit)
    });
    let interval = settings.autosave_minutes;
    let interval = interval.map(AutosaveInterval::from_minutes);
    let versions = settings.autosave_versions.map(VersionCount::new);
    let checks = [
        (SCALE, scale == Some(None)),
        (LENGTHS, lengths == Some(None)),
        (AUTOSAVE_MINUTES, interval == Some(None)),
        (AUTOSAVE_VERSIONS, versions == Some(None)),
    ];
    let problems = checks.into_iter().filter(|(_, is_wrong)| *is_wrong);
    let problems = problems.map(|(name, _)| SettingsProblem::WrongValue { name });
    let arrangements = Workspace::ALL.into_iter().filter_map(|workspace| {
        let stored = settings
            .arrangements
            .get(workspace.descriptor().id.as_str())?;
        Some((workspace, arrangement_map::to_arrangement(stored)))
    });
    let preferences = Preferences {
        language: settings.language.clone(),
        look: LookPreferences {
            control_size: settings.control_size,
            following: match settings.follows_system {
                Some(false) => Following::Off,
                Some(true) | None => Following::On,
            },
            theme: settings.theme.clone(),
            theme_mode: settings.theme_mode,
            light_theme: settings.light_theme.clone(),
            light_theme_mode: settings.light_theme_mode,
            dark_theme: settings.dark_theme.clone(),
            dark_theme_mode: settings.dark_theme_mode,
            motion: match settings.reduced_motion {
                Some(true) => Motion::Reduced,
                Some(false) | None => Motion::AsPlatform,
            },
        },
        scale: scale.flatten().unwrap_or_default(),
        shortcuts: settings.shortcuts.clone(),
        window: settings.window.map(arrangement_map::to_place),
        full_screen: settings.full_screen.map(arrangement_map::to_monitor),
        arrangements: arrangements.collect(),
        floating_notice: match settings.floating_notice {
            Some(false) => FloatingNotice::Unwanted,
            Some(true) | None => FloatingNotice::Wanted,
        },
        pre_release_question: match settings.pre_release_question {
            Some(false) => PreReleaseQuestion::Unwanted,
            Some(true) | None => PreReleaseQuestion::Wanted,
        },
        display: match settings.xwayland {
            Some(true) => DisplayPath::XWayland,
            Some(false) | None => DisplayPath::Native,
        },
        wheel: match settings.wheel_zooms {
            Some(true) => Wheel::Zooms,
            Some(false) | None => Wheel::Scrolls,
        },
        lengths: lengths.flatten().unwrap_or_default(),
        autosave: Autosave {
            switch: match settings.autosave {
                Some(false) => AutosaveSwitch::Off,
                Some(true) | None => AutosaveSwitch::On,
            },
            interval: interval.flatten().unwrap_or_default(),
            versions: versions.flatten().unwrap_or_default(),
        },
        recent_projects: {
            let files = settings.recent_projects.iter();
            RecentProjects::new(files.map(|file| FileLocation::new(PathBuf::from(file))))
        },
    };
    (preferences, problems.collect())
}

/// The settings that keep `preferences`; the normal size is left to the program.
pub(crate) fn to_settings(preferences: &Preferences) -> Settings {
    let scale = Some(preferences.scale).filter(|scale| *scale != UiScale::default());
    let look = &preferences.look;
    let autosave = preferences.autosave;
    let interval = Some(autosave.interval).filter(|one| *one != AutosaveInterval::default());
    let versions = Some(autosave.versions).filter(|one| *one != VersionCount::default());
    let arrangements = preferences.arrangements.iter();
    let arrangements = arrangements.map(|(workspace, arrangement)| {
        let id = workspace.descriptor().id.as_str().to_owned();
        (id, arrangement_map::from_arrangement(arrangement))
    });
    Settings {
        language: preferences.language.clone(),
        follows_system: match look.following {
            Following::On => None,
            Following::Off => Some(false),
        },
        control_size: look.control_size,
        theme: look.theme.clone(),
        theme_mode: look.theme_mode,
        light_theme: look.light_theme.clone(),
        light_theme_mode: look.light_theme_mode,
        dark_theme: look.dark_theme.clone(),
        dark_theme_mode: look.dark_theme_mode,
        reduced_motion: match look.motion {
            Motion::AsPlatform => None,
            Motion::Reduced => Some(true),
        },
        scale: scale.map(|scale| scale.percent().into()),
        shortcuts: preferences.shortcuts.clone(),
        window: preferences.window.map(arrangement_map::from_place),
        full_screen: preferences.full_screen.map(arrangement_map::from_monitor),
        arrangements: arrangements.collect(),
        floating_notice: match preferences.floating_notice {
            FloatingNotice::Wanted => None,
            FloatingNotice::Unwanted => Some(false),
        },
        pre_release_question: match preferences.pre_release_question {
            PreReleaseQuestion::Wanted => None,
            PreReleaseQuestion::Unwanted => Some(false),
        },
        xwayland: match preferences.display {
            DisplayPath::Native => None,
            DisplayPath::XWayland => Some(true),
        },
        wheel_zooms: match preferences.wheel {
            Wheel::Scrolls => None,
            Wheel::Zooms => Some(true),
        },
        lengths: length_id(preferences.lengths),
        autosave: match autosave.switch {
            AutosaveSwitch::On => None,
            AutosaveSwitch::Off => Some(false),
        },
        autosave_minutes: interval.map(|interval| interval.minutes().into()),
        autosave_versions: versions.map(|versions| versions.get().into()),
        recent_projects: {
            let files = preferences.recent_projects.files().iter();
            // TOML holds no path that is not Unicode.
            let files = files.filter_map(|file| file.as_path().to_str());
            files.map(str::to_owned).collect()
        },
    }
}

/// The ID of `unit`, or `None` for the default.
fn length_id(unit: LengthUnit) -> Option<String> {
    let mut units = LENGTH_UNITS.iter();
    let (id, _) = units.find(|(_, known)| *known == unit)?;
    (unit != LengthUnit::default()).then(|| (*id).to_owned())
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
            follows_system: Some(false),
            theme: Some("own".to_owned()),
            theme_mode: ProfileChoice::Dark,
            light_theme: Some("own".to_owned()),
            light_theme_mode: ProfileChoice::LightContrast,
            dark_theme: Some("own".to_owned()),
            dark_theme_mode: ProfileChoice::DarkContrast,
            reduced_motion: Some(true),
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
            pre_release_question: Some(false),
            xwayland: Some(true),
            wheel_zooms: Some(true),
            lengths: Some("in-fraction".to_owned()),
            autosave: Some(false),
            autosave_minutes: Some(20),
            autosave_versions: Some(3),
            recent_projects: vec!["/layouts/harbour.spwk".to_owned()],
        };
        let (preferences, problems) = to_preferences(&settings);
        assert_eq!(problems, []);
        assert_eq!(to_settings(&preferences), settings);
    }

    #[test]
    fn a_value_out_of_range_is_a_problem() {
        let settings = Settings {
            scale: Some(300),
            lengths: Some("league".to_owned()),
            autosave_minutes: Some(0),
            autosave_versions: Some(1000),
            ..Settings::default()
        };
        let (preferences, problems) = to_preferences(&settings);
        assert_eq!(preferences, Preferences::default());
        let expected = ["scale", "lengths", "autosave-minutes", "autosave-versions"]
            .map(|name| SettingsProblem::WrongValue { name });
        assert_eq!(problems, expected);
    }
}
