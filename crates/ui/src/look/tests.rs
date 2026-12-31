// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The theme in use for each reported appearance and saved choice.

use spwk_ports_platform::api::PlatformScheme;

use super::*;

const COLOURS: ContrastColours = ContrastColours {
    window: [0x20, 0x20, 0x20],
    window_text: [0xFF, 0xFF, 0xFF],
    hot_light: [0x75, 0xE9, 0xFC],
    grey_text: [0xA6, 0xA6, 0xA6],
    highlight: [0x8E, 0xE3, 0xF0],
    highlight_text: [0x26, 0x3B, 0x50],
    button_face: [0x20, 0x20, 0x20],
    button_text: [0xFF, 0xFF, 0xFF],
};

/// The ID of the bundled theme with these values, or `None` for a theme of its own.
fn chosen(preferences: &LookPreferences, look: PlatformLook) -> Option<String> {
    let default = spwk_theme::api::default_theme().unwrap();
    let others = spwk_theme::api::bundled_themes(&default).unwrap();
    let theme = chosen_theme(&default, &others, preferences, &look).into_theme();
    let mut all = std::iter::once(&default).chain(&others);
    let found = all.find(|one| *one.theme() == theme)?;
    Some(found.id().to_owned())
}

fn reporting(scheme: Option<ColourScheme>, contrast: PlatformContrast) -> PlatformLook {
    PlatformLook {
        scheme: scheme.map_or(PlatformScheme::NoPreference, PlatformScheme::Prefers),
        contrast,
        ..PlatformLook::default()
    }
}

#[test]
fn the_theme_follows_the_platform() {
    let light = Some(ColourScheme::Light);
    let dark = Some(ColourScheme::Dark);
    let preferences = LookPreferences {
        theme: Some("dimmed".to_owned()),
        ..LookPreferences::default()
    };
    for (scheme, contrast, expected) in [
        (light, PlatformContrast::Normal, Some("light")),
        (dark, PlatformContrast::Normal, Some("dark")),
        (None, PlatformContrast::Normal, Some("dimmed")),
        (light, PlatformContrast::High, Some("high-contrast-light")),
        (dark, PlatformContrast::High, Some("high-contrast-dark")),
        (None, PlatformContrast::High, Some("high-contrast-dark")),
        (light, PlatformContrast::Colours(COLOURS), None),
    ] {
        let chosen = chosen(&preferences, reporting(scheme, contrast));
        assert_eq!(chosen.as_deref(), expected, "{scheme:?} {contrast:?}");
    }
}

#[test]
fn the_user_picks_the_light_and_the_dark_theme_or_one_for_always() {
    let preferences = LookPreferences {
        theme: Some("high-contrast-light".to_owned()),
        light_theme: Some("not there".to_owned()),
        dark_theme: Some("dimmed".to_owned()),
        ..LookPreferences::default()
    };
    let choose = |preferences, scheme| {
        chosen(
            preferences,
            reporting(Some(scheme), PlatformContrast::Normal),
        )
    };
    let dark = choose(&preferences, ColourScheme::Dark);
    assert_eq!(dark.as_deref(), Some("dimmed"));
    let light = choose(&preferences, ColourScheme::Light);
    assert_eq!(light.as_deref(), Some("light"));

    let always = LookPreferences {
        following: Following::Off,
        ..preferences
    };
    let look = reporting(Some(ColourScheme::Dark), PlatformContrast::Colours(COLOURS));
    assert_eq!(
        chosen(&always, look).as_deref(),
        Some("high-contrast-light")
    );
}

#[test]
fn a_contrast_theme_gives_its_colours() {
    let default = spwk_theme::api::default_theme().unwrap();
    let others = spwk_theme::api::bundled_themes(&default).unwrap();
    let look = reporting(None, PlatformContrast::Colours(COLOURS));
    let theme = chosen_theme(&default, &others, &LookPreferences::default(), &look).into_theme();
    let window = theme.colour(ColourToken::SurfacePanel);
    assert_eq!(window, Colour::opaque(0x20, 0x20, 0x20));
}
