// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The theme System contrast, made of the colours of a contrast theme of the platform (design
//! system 03 §3).

use crate::colour::Colour;
use crate::contrast;
use crate::contrast::SAFETY_TOKENS;
use crate::error::ThemeError;
use crate::installed::InstalledTheme;
use crate::manifest::Mode;
use crate::theme::Theme;
use crate::token::ColourToken;
use crate::token::ColourToken as C;
use crate::token::LengthToken;

/// The ground that is neither dark nor light.
const MID_GREY: Colour = Colour::opaque(0x80, 0x80, 0x80);

/// The colours that a contrast theme of the platform gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemColours {
    /// The ground of everything.
    pub window: Colour,
    /// Text and lines on the ground.
    pub window_text: Colour,
    /// Links.
    pub hot_light: Colour,
    /// Text of what is unavailable.
    pub grey_text: Colour,
    /// The ground of what is selected.
    pub highlight: Colour,
    /// Text on what is selected.
    pub highlight_text: Colour,
    /// The ground of buttons.
    pub button_face: Colour,
    /// Text and outlines of buttons.
    pub button_text: Colour,
}

impl SystemColours {
    /// Which tokens get which colour. Tokens that refer to one of them follow it.
    const fn roles(&self) -> [(Colour, &'static [ColourToken]); 8] {
        [
            (
                self.window,
                &[
                    C::SurfaceWindow,
                    C::SurfacePanel,
                    C::SurfaceRaised,
                    C::SurfaceSunken,
                    C::SurfaceHover,
                    C::SurfacePressed,
                    C::CanvasBackground,
                    C::SceneBackground,
                    C::SceneGround,
                ],
            ),
            (
                self.window_text,
                &[
                    C::TextPrimary,
                    C::TextSecondary,
                    C::BorderHairline,
                    C::BorderControl,
                    C::CanvasGridMinor,
                    C::CanvasGridMajor,
                    C::SceneGrid,
                    C::FocusRing,
                    C::AccentEdge,
                    C::SelectionIndicator,
                ],
            ),
            (
                self.grey_text,
                &[
                    C::TextDisabled,
                    C::ButtonLabelDisabled,
                    C::ButtonBorderDisabled,
                ],
            ),
            (self.hot_light, &[C::TextLink]),
            (
                self.highlight,
                &[C::AccentFill, C::SelectionFill, C::BorderHover],
            ),
            (
                self.highlight_text,
                &[C::AccentOnFill, C::SelectionOnFill, C::FocusInner],
            ),
            (
                self.button_face,
                &[C::ButtonFillRest, C::ButtonFillHover, C::ButtonFillPressed],
            ),
            (
                self.button_text,
                &[
                    C::ButtonLabelRest,
                    C::ButtonBorderRest,
                    C::ButtonDestructiveLabelRest,
                    C::ButtonDestructiveBorderRest,
                ],
            ),
        ]
    }
}

/// The tokens of states and of safety, which the platform has no colours for.
///
/// A colour comes after those that it is drawn on.
const STATES: [ColourToken; 18] = [
    C::StatusError,
    C::StatusErrorText,
    C::StatusWarning,
    C::StatusWarningText,
    C::StatusSuccess,
    C::StatusSuccessText,
    C::SafetyStopFill,
    C::SafetyStopOnFill,
    C::CanvasPolarityA,
    C::CanvasPolarityB,
    C::ControlPanelTrackFree,
    C::ControlPanelRoute,
    C::ControlPanelOccupied,
    C::ControlPanelUnknown,
    C::ControlPanelShortCircuit,
    C::ControlPanelSignalStop,
    C::ControlPanelSignalProceed,
    C::ControlPanelSignalCaution,
];

/// A theme made of the colours of the platform.
#[derive(Clone, Debug, PartialEq)]
pub struct SystemContrast {
    /// Its values.
    pub theme: Theme,
    /// The safety colours that are not those of the theme that suits the ground, because they would
    /// be too hard to see there.
    pub replaced: Vec<ColourToken>,
}

/// Gives the roles of the interface the colours of the platform and takes those of states and of
/// safety from the high-contrast theme that suits the ground, `dark` or `light`.
///
/// Where such a colour is below its minimum, the one of the other theme takes its place if it is
/// easier to read.
///
/// # Errors
///
/// Returns [`ThemeError`] when a token has no value, which complete themes rule out.
pub fn system_contrast(
    colours: &SystemColours,
    dark: &InstalledTheme,
    light: &InstalledTheme,
) -> Result<SystemContrast, ThemeError> {
    let (first, second) = if colours.window.luminance() < MID_GREY.luminance() {
        (dark, light)
    } else {
        (light, dark)
    };
    let mut settings = first.settings().clone();
    for (colour, tokens) in colours.roles() {
        for token in tokens {
            settings.colours.replace(*token, colour);
        }
    }
    // Every surface has one colour, so an outline shows what is under the pointer.
    let outline = first.theme().length(LengthToken::StrokeContrastBorder);
    settings.lengths.replace(LengthToken::StrokeHover, outline);

    let mut theme = Theme::resolve(Mode::HighContrast, &settings)?;
    let mut replaced = Vec::new();
    for token in STATES {
        let margin = |colour| contrast::margin(&theme, token, colour);
        let other = second.theme().colour(token);
        let kept = margin(theme.colour(token));
        if kept < 1.0 && margin(other) > kept {
            settings.colours.replace(token, other);
            theme = Theme::resolve(Mode::HighContrast, &settings)?;
            if SAFETY_TOKENS.contains(&token) {
                replaced.push(token);
            }
        }
    }
    Ok(SystemContrast { theme, replaced })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::bundled::bundled_themes;
    use crate::installed::default_theme;
    use crate::opposites;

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
                "#2D3236", "#FFFFFF", "#70EBDE", "#A6A6A6", "#A1BFDE", "#212D3B", "#2D3236",
                "#B6F6F0",
            ],
        ),
        (
            "hc2",
            [
                "#000000", "#FFFFFF", "#8080FF", "#A6A6A6", "#D6B4FD", "#2B2B2B", "#000000",
                "#FFEE32",
            ],
        ),
        (
            "hcblack",
            [
                "#202020", "#FFFFFF", "#75E9FC", "#A6A6A6", "#8EE3F0", "#263B50", "#202020",
                "#FFFFFF",
            ],
        ),
        (
            "hcwhite",
            [
                "#FFFAEF", "#3D3D3D", "#1C5E75", "#676767", "#903909", "#FFF5E3", "#FFFAEF",
                "#202020",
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
    fn states_with_different_meanings_look_different_on_every_ground() {
        let hues = [
            [1, 1, 1],
            [1, 0, 0],
            [0, 1, 0],
            [0, 0, 1],
            [1, 1, 0],
            [0, 1, 1],
            [1, 0, 1],
        ];
        for tone in (0..=u8::MAX).step_by(15) {
            for hue in hues {
                let [red, green, blue] = hue.map(|part| part * tone);
                let mut colours = colours("#000000", "#FFFFFF");
                colours.window = Colour::opaque(red, green, blue);
                let theme = theme(&colours);
                for token in STATES {
                    let is_distinct = opposites::is_distinct(&theme, token, theme.colour(token));
                    assert!(is_distinct, "{} on {:?}", token.name(), colours.window);
                }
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
            (C::TextDisabled, colours.grey_text),
            (C::TextLink, colours.hot_light),
            (C::BorderHover, colours.highlight),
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
        assert_eq!(
            theme.length(LengthToken::StrokeHover),
            theme.length(LengthToken::StrokeContrastBorder)
        );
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
        for (window, text, source) in [("#000000", "#FFFFFF", dark), ("#FFFFFF", "#000000", light)]
        {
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
}
