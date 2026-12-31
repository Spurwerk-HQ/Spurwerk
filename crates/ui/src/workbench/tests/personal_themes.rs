// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Personal theme selection and the accessible contrast notice.

use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_ports_platform::api::{
    ColourScheme, PlatformContrast, PlatformLook, PlatformScheme, ProfileChoice,
};
use spwk_theme::api;
use spwk_theme::api::ColourToken;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::Pack;
use spwk_theme::api::ProfileMode;
use spwk_ui_kit::api::Platform;

use super::Start;
use super::Window;
use super::always;
use super::in_language;
use crate::preferences::Preferences;

/// A theme based on Dark that sets what `tokens` says.
pub(super) fn user_theme(tokens: &str) -> InstalledTheme {
    let source = format!(
        "schema = 2\nid = \"own\"\nname = \"My own\"\naccent = \"#008478\"\n\
         [extensions.\"org.spurwerk.spurwerk\"]\nversion = 1\n\
         [extensions.\"org.spurwerk.spurwerk\".data]\nversion = \"1.0\"\n\
         base = \"dark\"\nmode = \"dark\"\n\
         [extensions.\"org.spurwerk.spurwerk\".data.tokens]\n{tokens}\n"
    );
    let pack = Pack::parse(&source).expect("a personal profile with valid common palettes");
    let dark = api::default_theme().expect("bundled base theme");
    let (mut themes, refused) = api::install(&dark, &[], vec![pack]);
    assert!(refused.is_empty(), "{refused:?}");
    themes.pop().expect("one personal profile")
}

#[test]
fn a_theme_of_the_user_changes_the_look_at_once() {
    let mut window = Start {
        platform: Platform::Linux,
        user_themes: vec![user_theme("surface.window = \"#010203\"\n")],
        ..Start::default()
    }
    .open();
    let window_colour = |window: &Window| {
        let kit = &window.harness.state().kit;
        kit.colour(ColourToken::SurfaceWindow)
    };
    let before = window_colour(&window);
    window.open_settings("settings-appearance");
    window.tab_to("Theme");
    window.press(Modifiers::NONE, Key::Space);
    window
        .harness
        .get_by_role_and_label(Role::ListBoxOption, "Dark");
    window.press(Modifiers::NONE, Key::End);
    window.press(Modifiers::NONE, Key::Enter);
    let after = window_colour(&window);
    assert_ne!(after, before);
    assert_eq!([after.r(), after.g(), after.b()], [1, 2, 3]);
    let saved = window.saved.borrow();
    let theme = saved.last().and_then(|saved| saved.look.theme.as_deref());
    assert_eq!(theme, Some("own"));
}

#[test]
fn the_settings_warn_of_colours_that_are_hard_to_see() {
    for (tokens, expected) in [
        (
            "safety.stop-fill = \"#1A1B1E\"\n",
            "Some colours or sizes of this theme would hide safety controls or safety states. \
             Spurwerk uses those of its base theme instead: safety.stop-fill",
        ),
        (
            "size.safety-min = 0\n",
            "Some colours or sizes of this theme would hide safety controls or safety states. \
             Spurwerk uses those of its base theme instead: size.safety-min",
        ),
        (
            "selection.on-fill = \"#808080\"\n",
            "2 combinations of colours in this theme have too little contrast.",
        ),
        (
            "safety.stop-fill = \"#1A1B1E\"\nselection.on-fill = \"#808080\"\n",
            "Spurwerk uses the values of the base theme for safety.stop-fill. \
             2 other colour pairs have too little contrast.",
        ),
    ] {
        let mut window = Start {
            platform: Platform::Linux,
            user_themes: vec![user_theme(tokens)],
            preferences: Preferences {
                look: always("own"),
                ..Preferences::default()
            },
            ..Start::default()
        }
        .open();
        window.open_settings("settings-appearance");
        window
            .harness
            .get_by(|node| node.role() == Role::Label && node.value().as_deref() == Some(expected));
        let field = window
            .harness
            .get_by_role_and_label(Role::ComboBox, "Theme");
        let description = field.accesskit_node().description();
        assert_eq!(description.as_deref(), Some(expected));
        window.pick_text("Profile mode", "Light");
        assert!(window.harness.query_by_value(expected).is_none());
        window.pick_text("Profile mode", "Profile default");
        window
            .harness
            .get_by(|node| node.role() == Role::Label && node.value().as_deref() == Some(expected));
    }
}

fn profile_settings(platform: Platform, tag: &str) -> Window {
    let mut window = Start {
        platform,
        user_themes: vec![user_theme("surface.window = \"#010203\"")],
        preferences: Preferences {
            look: always("own"),
            ..in_language(tag)
        },
        ..Start::default()
    }
    .open();
    window.open_settings("settings-appearance");
    window
}

#[test]
fn command_full_stop_closes_the_profile_list_before_settings() {
    for field in ["Theme", "Profile mode"] {
        let mut window = profile_settings(Platform::MacOs, "en-GB");
        window.tab_to(field);
        window.press(Modifiers::NONE, Key::Space);
        window.harness.get_by_role(Role::ListBox);
        window.press(Modifiers::COMMAND, Key::Period);
        assert!(window.harness.query_by_role(Role::ListBox).is_none());
        assert_eq!(window.focused().as_deref(), Some(field));
        window.press(Modifiers::COMMAND, Key::Period);
        assert!(
            window
                .harness
                .query_by_role_and_label(Role::ComboBox, field)
                .is_none()
        );
    }
}

#[test]
fn the_profile_mode_follows_its_theme_in_both_languages() {
    for (tag, field, default, dark, light) in [
        ("en-GB", "Profile mode", "Profile default", "Dark", "Light"),
        ("de-DE", "Profilmodus", "Profilvorgabe", "Dunkel", "Hell"),
    ] {
        let mut window = profile_settings(Platform::Linux, tag);
        window.tab_to("Theme");
        window.press(Modifiers::NONE, Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(field));
        let current = |window: &Window| {
            let node = window.harness.get_by_role_and_label(Role::ComboBox, field);
            node.accesskit_node().value()
        };
        assert_eq!(current(&window).as_deref(), Some(default));
        window.press(Modifiers::NONE, Key::Space);
        let option = window
            .harness
            .get_by_role_and_label(Role::ListBoxOption, default);
        assert_eq!(option.accesskit_node().is_selected(), Some(true));
        window.press(Modifiers::NONE, Key::ArrowDown);
        assert_eq!(window.focused().as_deref(), Some(dark));
        window.press(Modifiers::NONE, Key::Escape);
        assert_eq!(window.focused().as_deref(), Some(field));
        assert_eq!(current(&window).as_deref(), Some(default));
        window.press(Modifiers::NONE, Key::Space);
        window.press(Modifiers::NONE, Key::ArrowDown);
        window.press(Modifiers::NONE, Key::ArrowDown);
        window.press(Modifiers::NONE, Key::Enter);
        assert_eq!(window.focused().as_deref(), Some(field));
        assert_eq!(current(&window).as_deref(), Some(light));
        window.tab_to("Theme");
        window.press(Modifiers::NONE, Key::Space);
        window.press(Modifiers::NONE, Key::Enter);
        assert_eq!(current(&window).as_deref(), Some(light));
        assert!(window.harness.state().kit.theme().is_light());
        let saved = window.saved.borrow().last().expect("saved choice").clone();
        assert_eq!(saved.look.theme_mode, ProfileChoice::Light);
        let reopened = Start {
            user_themes: vec![user_theme("surface.window = \"#010203\"")],
            preferences: saved,
            ..Start::default()
        }
        .open();
        assert!(reopened.harness.state().kit.theme().is_light());
        window.pick_text("Theme", dark);
        assert!(
            window
                .harness
                .query_by_role_and_label(Role::ComboBox, field)
                .is_none()
        );
        window.pick_text("Theme", "My own");
        assert_eq!(current(&window).as_deref(), Some(default));
    }
}

#[test]
fn one_profile_can_use_different_palettes_for_each_system_preference() {
    let light = PlatformLook {
        scheme: PlatformScheme::Prefers(ColourScheme::Light),
        contrast: PlatformContrast::Normal,
        ..PlatformLook::default()
    };
    let mut window = Start {
        platform: Platform::Linux,
        look: Some(light),
        user_themes: vec![user_theme("surface.window = \"#010203\"")],
        ..Start::default()
    }
    .open();
    window.open_settings("settings-appearance");
    window.pick_text("Light theme", "My own");
    window.pick_text("Dark theme", "My own");
    let modes = [
        "Profile default",
        "Dark",
        "Light",
        "High contrast dark",
        "High contrast light",
    ];
    assert_eq!(window.options("settings-light-theme-mode"), modes);
    assert_eq!(window.options("settings-dark-theme-mode"), modes);
    window.pick_text("Light theme mode", "High contrast light");
    window.pick_text("Dark theme mode", "Dark");
    let prefs = window
        .saved
        .borrow()
        .last()
        .expect("saved profile choices")
        .look
        .clone();
    assert_eq!(prefs.theme_mode, ProfileChoice::AsProfile);
    assert_eq!(prefs.light_theme_mode, ProfileChoice::LightContrast);
    assert_eq!(prefs.dark_theme_mode, ProfileChoice::Dark);
    let mode = |window: &Window| window.harness.state().kit.theme().display_mode();
    assert_eq!(mode(&window), ProfileMode::LightContrast);
    let dark = PlatformLook {
        scheme: PlatformScheme::Prefers(ColourScheme::Dark),
        ..light
    };
    window.looks.look.set(Some(dark));
    window.harness.run();
    assert_eq!(mode(&window), ProfileMode::Dark);
    window.looks.look.set(Some(PlatformLook {
        contrast: PlatformContrast::High,
        ..dark
    }));
    window.harness.run();
    assert_eq!(mode(&window), ProfileMode::DarkContrast);
    window.looks.look.set(Some(light));
    window.harness.run();
    assert_eq!(mode(&window), ProfileMode::LightContrast);
    assert_eq!(window.harness.state().preferences.look, prefs);
}
