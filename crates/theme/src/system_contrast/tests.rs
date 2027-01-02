// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeSet;

use super::*;
use crate::bundled::bundled_themes;
use crate::installed::default_theme;

fn colour(hex: &str) -> Colour {
    Colour::from_hex(hex).unwrap()
}

/// Colours that differ from each other, on the ground `window` with the text `text`.
fn colours(window: &str, text: &str) -> SystemColours {
    SystemColours {
        window: colour(window),
        window_text: colour(text),
        hot_light: colour("#75E9FC"),
        grey_text: colour("#A6A6A6"),
        highlight: colour("#8EE3F0"),
        highlight_text: colour("#263B50"),
        button_face: colour("#101010"),
        button_text: colour("#F0F0F0"),
    }
}

fn high_contrast() -> [InstalledTheme; 2] {
    let themes = bundled_themes(&default_theme().unwrap()).unwrap();
    ["high-contrast-dark", "high-contrast-light"]
        .map(|id| themes.iter().find(|one| one.id() == id).unwrap().clone())
}

fn built(colours: &SystemColours) -> SystemContrast {
    let [dark, light] = high_contrast();
    system_contrast(colours, &dark, &light).unwrap()
}

fn theme(colours: &SystemColours) -> Theme {
    built(colours).theme
}

/// The colours that the four contrast themes of Windows 11 set in their files, window first and
/// then in the order of [`SystemColours`].
const WINDOWS_11: [(&str, [&str; 8]); 4] = [
    (
        "hc1",
        [
            "#2D3236", "#FFFFFF", "#70EBDE", "#A6A6A6", "#A1BFDE", "#212D3B", "#2D3236", "#B6F6F0",
        ],
    ),
    (
        "hc2",
        [
            "#000000", "#FFFFFF", "#8080FF", "#A6A6A6", "#D6B4FD", "#2B2B2B", "#000000", "#FFEE32",
        ],
    ),
    (
        "hcblack",
        [
            "#202020", "#FFFFFF", "#75E9FC", "#A6A6A6", "#8EE3F0", "#263B50", "#202020", "#FFFFFF",
        ],
    ),
    (
        "hcwhite",
        [
            "#FFFAEF", "#3D3D3D", "#1C5E75", "#676767", "#903909", "#FFF5E3", "#FFFAEF", "#202020",
        ],
    ),
];

#[test]
fn the_contrast_themes_of_windows_11_keep_every_safety_colour_readable() {
    for (name, values) in WINDOWS_11 {
        let [
            window,
            window_text,
            hot_light,
            grey_text,
            highlight,
            highlight_text,
            button_face,
            button_text,
        ] = values.map(colour);
        let built = built(&SystemColours {
            window,
            window_text,
            hot_light,
            grey_text,
            highlight,
            highlight_text,
            button_face,
            button_text,
        });
        assert_eq!(built.replaced, [], "{name}");
        for token in SAFETY_TOKENS {
            let colour = built.theme.colour(token);
            let is_readable = contrast::is_readable(&built.theme, token, colour);
            assert!(is_readable, "{} in {name}", token.name());
        }
        for (token, expected) in [
            (C::SurfacePanel, window),
            (C::TextPrimary, window_text),
            (C::TextLink, hot_light),
            (C::TextDisabled, grey_text),
            (C::AccentFill, highlight),
            (C::AccentOnFill, highlight_text),
            (C::ButtonFillRest, button_face),
            (C::ButtonLabelRest, button_text),
        ] {
            assert_eq!(
                built.theme.colour(token),
                expected,
                "{} in {name}",
                token.name()
            );
        }
    }
}

#[test]
fn only_unsafe_pairs_get_their_own_surface() {
    for window in [
        "#000000", "#FFFFFF", "#6E6E6E", "#7F7F7F", "#808080", "#C00000",
    ] {
        let colours = colours(window, "#FFFFFF");
        let theme = theme(&colours);
        assert_eq!(theme.colour(C::SurfaceWindow), colours.window);
        assert_eq!(theme.colour(C::SurfaceSunken), colours.window);
        assert_eq!(theme.colour(C::TextPrimary), colours.window_text);
        assert_eq!(theme.safety_surface(C::TextPrimary), None);
        let stop = theme.safety_surface(C::SafetyStopFill);
        assert_eq!(stop.is_none(), matches!(window, "#000000" | "#FFFFFF"));
        for token in SAFETY_TOKENS {
            let ink = theme.colour(token);
            assert!(
                contrast::is_readable(&theme, token, ink),
                "{} on {window}",
                token.name()
            );
            if let Some(plate) = theme.safety_surface(token) {
                assert!(ink.contrast_on(plate) > ink.contrast_on(colours.window));
                if matches!(
                    token,
                    C::StatusWarning | C::StatusError | C::ControlPanelSignalStop
                ) {
                    let symbol = theme.protected_symbol(token).expect("a non-text backing");
                    assert_eq!(Some(symbol.ink()), ink.opaque_rgb());
                    assert_eq!(symbol.backing(), plate.opaque_rgb());
                } else if matches!(token, C::StatusErrorText | C::SafetyStopFill) {
                    assert!(theme.protected_symbol(token).is_none());
                }
                assert_eq!(
                    theme
                        .without_motion()
                        .with_text_scale(2.0)
                        .safety_surface(token),
                    Some(plate)
                );
            }
        }
        for problem in contrast::check_contrast(&theme) {
            assert!(
                problem
                    .foreground
                    .iter()
                    .all(|token| !SAFETY_TOKENS.contains(token)),
                "{problem}"
            );
        }
    }
}

#[test]
fn track_power_leaves_the_platform_only_where_its_text_is_illegible() {
    let [dark, light] = high_contrast();
    let label = C::TrackPowerLabelRest;
    let legible = theme(&colours("#4E4E4E", "#FFFFFF"));
    assert_eq!(legible.colour(label), colour("#FFFFFF"));
    assert_eq!(legible.colour(C::TrackPowerFillRest), colour("#4E4E4E"));
    for (window, suited) in [("#101010", &dark), ("#FFFFFF", &light)] {
        let same = theme(&colours(window, window));
        for token in PLATFORM_TEXT.into_iter().chain(contrast::SAFETY_FILLS) {
            assert_eq!(same.colour(token), suited.theme().colour(token), "{window}");
        }
    }
}

#[test]
fn a_safety_colour_from_the_other_theme_is_told() {
    let built = built(&colours("#7F7F7F", "#FFFFFF"));
    let [dark, _] = high_contrast();
    for token in &built.replaced {
        assert_ne!(built.theme.colour(*token), dark.theme().colour(*token));
    }
    assert_ne!(built.replaced, []);
}

#[test]
fn every_role_has_the_colour_that_the_design_system_gives_it() {
    let colours = colours("#202020", "#FFFFFF");
    let theme = theme(&colours);
    let expected = [
        (C::SurfaceRaised, colours.window),
        (C::MenuFill, colours.window),
        (C::PanelHeaderFill, colours.window),
        (C::TextSecondary, colours.window_text),
        (C::DialogBorder, colours.window_text),
        (C::TabBarSelected, colours.window_text),
        (C::ThrottleTrackRest, colours.window),
        (C::ThrottleValueRest, colours.window_text),
        (C::ThrottleThumbRest, colours.window_text),
        (C::ThrottleReadout, colours.window_text),
        (C::TextDisabled, colours.grey_text),
        (C::TextLink, colours.hot_light),
        (C::TableRowSelected, colours.highlight),
        (C::ButtonPrimaryFillRest, colours.highlight),
        (C::ButtonPrimaryLabelRest, colours.highlight_text),
        (C::ButtonFillPressed, colours.button_face),
        (C::ButtonDestructiveLabelRest, colours.button_text),
    ];
    for (token, colour) in expected {
        assert_eq!(theme.colour(token), colour, "{}", token.name());
    }
    assert_eq!(theme.mode(), Mode::HighContrast);
    assert!(theme.uses_system_colours());
}

#[test]
fn no_role_is_left_out() {
    let colours = colours("#000000", "#FFFFFF");
    let mapped = colours.roles().map(|(_, tokens)| tokens).concat();
    let known: BTreeSet<_> = mapped.iter().chain(&STATES).copied().collect();
    assert_eq!(
        known.len(),
        mapped.len() + STATES.len(),
        "a token has two colours"
    );
    for token in ColourToken::ALL {
        let is_role = !token.name().starts_with("component.");
        assert!(!is_role || known.contains(token), "{}", token.name());
    }
}

#[test]
fn states_come_from_the_theme_that_suits_the_ground() {
    let [dark, light] = high_contrast();
    for (window, text, source) in [("#000000", "#FFFFFF", dark), ("#FFFFFF", "#000000", light)] {
        let theme = theme(&colours(window, text));
        for token in STATES {
            assert_eq!(
                theme.colour(token),
                source.theme().colour(token),
                "{}",
                token.name()
            );
        }
    }
}

#[test]
fn no_state_is_harder_to_read_than_in_the_other_theme() {
    let [dark, light] = high_contrast();
    for window in [
        "#2D3236", "#6E6E6E", "#7F7F7F", "#808080", "#FFFAEF", "#C00000",
    ] {
        let theme = theme(&colours(window, "#FFFFFF"));
        for token in STATES {
            let margin = contrast::margin(&theme, token, theme.colour(token));
            let others = [&dark, &light].map(|one| one.theme().colour(token));
            let best = others
                .map(|colour| contrast::margin(&theme, token, colour))
                .into_iter()
                .fold(0.0, f64::max);
            assert!(margin >= best.min(1.0), "{} on {window}", token.name());
        }
    }
}
