// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The theme System contrast, made of the colours of a contrast theme of the platform (design
//! system 03 §3).

use crate::colour::Colour;
use crate::contrast;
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
) -> Result<Theme, ThemeError> {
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
    for token in STATES {
        let margin = |colour| contrast::margin(&theme, token, colour);
        let other = second.theme().colour(token);
        let kept = margin(theme.colour(token));
        if kept < 1.0 && margin(other) > kept {
            settings.colours.replace(token, other);
            theme = Theme::resolve(Mode::HighContrast, &settings)?;
        }
    }
    Ok(theme)
}

#[cfg(test)]
mod tests {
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

    fn theme(colours: &SystemColours) -> Theme {
        let [dark, light] = high_contrast();
        system_contrast(colours, &dark, &light).unwrap()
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
