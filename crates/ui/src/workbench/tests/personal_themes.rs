// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Personal theme selection and the accessible contrast notice.

use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_ports_platform::api::ProfileChoice;
use spwk_theme::api;
use spwk_theme::api::ColourToken;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::Pack;
use spwk_theme::api::ProfileMode;
use spwk_ui_kit::api::Platform;

use super::Start;
use super::Window;
use super::in_language;
use crate::preferences::Preferences;

/// A theme based on Dark that sets what `tokens` says.
fn user_theme(tokens: &str) -> InstalledTheme {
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
    window.press(Modifiers::COMMAND, Key::Comma);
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
    let theme = saved.last().and_then(|saved| saved.theme.as_deref());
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
                theme: Some("own".to_owned()),
                ..Preferences::default()
            },
            ..Start::default()
        }
        .open();
        window.press(Modifiers::COMMAND, Key::Comma);
        window.harness.get_by_value(expected);
        let field = window
            .harness
            .get_by_role_and_label(Role::ComboBox, "Theme");
        let description = field.accesskit_node().description();
        assert_eq!(description.as_deref(), Some(expected));
        window.tab_to("Profile mode");
        window.press(Modifiers::NONE, Key::Space);
        window.press(Modifiers::NONE, Key::End);
        window.press(Modifiers::NONE, Key::Enter);
        let mode = window.harness.state().kit.theme().display_mode();
        assert_eq!(mode, ProfileMode::LightContrast);
        assert!(window.harness.query_by_value(expected).is_none());
        window.press(Modifiers::NONE, Key::Space);
        window.press(Modifiers::NONE, Key::Home);
        window.press(Modifiers::NONE, Key::Enter);
        window.harness.get_by_value(expected);
    }
}

fn profile_settings(platform: Platform, tag: &str) -> Window {
    let mut window = Start {
        platform,
        user_themes: vec![user_theme("surface.window = \"#010203\"")],
        preferences: Preferences {
            theme: Some("own".to_owned()),
            ..in_language(tag)
        },
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Comma);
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
        assert_eq!(saved.theme_mode, ProfileChoice::Light);
        let reopened = Start {
            user_themes: vec![user_theme("surface.window = \"#010203\"")],
            preferences: saved,
            ..Start::default()
        }
        .open();
        assert!(reopened.harness.state().kit.theme().is_light());
        window.tab_to("Theme");
        window.press(Modifiers::NONE, Key::Space);
        window.press(Modifiers::NONE, Key::Home);
        window.press(Modifiers::NONE, Key::Enter);
        assert!(
            window
                .harness
                .query_by_role_and_label(Role::ComboBox, field)
                .is_none()
        );
        window.press(Modifiers::NONE, Key::Space);
        window.press(Modifiers::NONE, Key::End);
        window.press(Modifiers::NONE, Key::Enter);
        assert_eq!(current(&window).as_deref(), Some(default));
    }
}
