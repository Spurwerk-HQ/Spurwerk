// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Personal theme selection and the accessible contrast notice.

use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_theme::api;
use spwk_theme::api::ColourToken;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::Pack;
use spwk_theme::api::PackSource;
use spwk_theme::api::TokenFile;
use spwk_ui_kit::api::Platform;

use super::Start;
use super::Window;
use super::always;
use crate::preferences::Preferences;

/// A theme based on Dark that sets what `tokens` says.
fn user_theme(tokens: &str) -> InstalledTheme {
    let source = PackSource {
        manifest: "schema = 1\nid = \"own\"\nversion = \"1.0.0\"\nmode = \"dark\"\n\
                   author = \"Someone\"\nlicence = \"MIT\"\n[name]\nen-GB = \"My own\"\n",
        token_files: &[TokenFile {
            name: "a.toml",
            text: tokens,
        }],
    };
    let pack = Pack::parse(&source).unwrap();
    let dark = api::default_theme().unwrap();
    let (mut themes, _) = api::install(&dark, &[], vec![pack]);
    themes.pop().unwrap()
}

#[test]
fn a_theme_of_the_user_changes_the_look_at_once() {
    let mut window = Start {
        platform: Platform::Linux,
        user_themes: vec![user_theme("[surface]\nwindow = \"#010203\"\n")],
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
            "[safety]\nstop-fill = \"#1A1B1E\"\n",
            "Some safety colours of this theme are too hard to see. Spurwerk uses those of its \
             base theme instead: safety.stop-fill",
        ),
        (
            "[selection]\non-fill = \"#808080\"\n",
            "2 combinations of colours in this theme have too little contrast.",
        ),
        (
            "[safety]\nstop-fill = \"#1A1B1E\"\n[selection]\non-fill = \"#808080\"\n",
            "Spurwerk uses base colours for safety.stop-fill. \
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
        window.harness.get_by_value(expected);
        let field = window
            .harness
            .get_by_role_and_label(Role::ComboBox, "Theme");
        let description = field.accesskit_node().description();
        assert_eq!(description.as_deref(), Some(expected));
    }
}
