// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Profile choices in persisted settings.

use spwk_ports_platform::api::{ControlSize, ProfileChoice};
use spwk_testkit::api::FakeFileService;

use super::{FILE, Settings, SettingsProblem, SettingsStore, folder, text, write};

#[test]
fn previous_schemas_use_the_profile_default_and_keep_the_existing_preferences() {
    for schema in [1, 2] {
        let files = FakeFileService::default();
        let original = format!(
            "schema = {schema}\ntheme = \"own\"\ncontrol-size = \"compact\"\nscale = 150\nextra = 5\n"
        );
        write(&files, &original);
        let (mut store, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, []);
        let settings = Settings {
            theme: Some("own".to_owned()),
            control_size: ControlSize::Compact,
            scale: Some(150),
            ..Settings::default()
        };
        assert_eq!(store.settings(), &settings);
        assert_eq!(settings.theme_mode, ProfileChoice::AsProfile);
        assert_eq!(text(&files, FILE), original);
        store
            .save(&files, settings)
            .expect("save the migrated settings");
        let saved = text(&files, FILE);
        assert!(saved.contains("schema = 3"));
        assert!(saved.contains("extra = 5"));
        assert!(!saved.contains("theme-mode"));
    }
}

#[test]
fn each_profile_mode_survives_a_restart_and_can_be_cleared() {
    let files = FakeFileService::default();
    let (mut store, _) = SettingsStore::load(&files, folder());
    for (mode, key) in [
        (ProfileChoice::Dark, "dark"),
        (ProfileChoice::Light, "light"),
        (ProfileChoice::DarkContrast, "dark-contrast"),
        (ProfileChoice::LightContrast, "light-contrast"),
    ] {
        let settings = Settings {
            theme: Some("own".to_owned()),
            theme_mode: mode,
            ..Settings::default()
        };
        store.save(&files, settings).expect("save the mode");
        let saved = text(&files, FILE);
        assert!(
            saved.contains(&format!("theme-mode = \"{key}\"")),
            "{saved}"
        );
        let (loaded, problems) = SettingsStore::load(&files, folder());
        assert_eq!(problems, []);
        assert_eq!(loaded.settings(), store.settings());
    }
    let settings = Settings {
        theme: Some("own".to_owned()),
        ..Settings::default()
    };
    store
        .save(&files, settings)
        .expect("restore the profile default");
    assert!(!text(&files, FILE).contains("theme-mode"));
}

#[test]
fn an_unknown_mode_keeps_the_profile_and_uses_its_default() {
    let files = FakeFileService::default();
    let old = "schema = 3\ntheme = \"own\"\ntheme-mode = \"missing\"\nscale = 150\n";
    write(&files, old);
    let (store, problems) = SettingsStore::load(&files, folder());
    assert_eq!(
        problems,
        [SettingsProblem::WrongValue { name: "theme-mode" }]
    );
    assert_eq!(store.settings().theme.as_deref(), Some("own"));
    assert_eq!(store.settings().theme_mode, ProfileChoice::AsProfile);
    assert_eq!(store.settings().scale, Some(150));
    assert_eq!(text(&files, FILE), old);
}
