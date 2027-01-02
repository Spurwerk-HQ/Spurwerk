// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The theme System contrast, made of the colours of a contrast theme of the platform (design
//! system 03 §3).

use flieder_design::SymbolInk;

use crate::colour::Colour;
use crate::contrast;
use crate::contrast::SAFETY_TOKENS;
use crate::error::ThemeError;
use crate::installed::InstalledTheme;
use crate::manifest::Mode;
use crate::theme::SafetySurface;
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

/// The safety tokens that show the text of the platform on its ground.
const PLATFORM_TEXT: [ColourToken; 3] = [
    C::TrackPowerLabelRest,
    C::TrackPowerSymbolOn,
    C::TrackPowerBorderRest,
];

/// Whether `token` can be read in `theme`.
fn can_be_read(theme: &Theme, token: ColourToken) -> bool {
    contrast::margin(theme, token, theme.colour(token)) >= 1.0
}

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
/// easier to read. A safety ink still below its minimum gets its own checked ground.
///
/// # Errors
///
/// Returns [`ThemeError`] for incomplete themes or when neither supplied palette
/// offers a readable ground for a safety colour.
pub fn system_contrast(
    colours: &SystemColours,
    dark: &InstalledTheme,
    light: &InstalledTheme,
) -> Result<SystemContrast, ThemeError> {
    let (first, second) = if colours.window.contrast_with_black() < MID_GREY.contrast_with_black() {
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
    if !PLATFORM_TEXT
        .iter()
        .all(|token| can_be_read(&theme, *token))
    {
        for token in PLATFORM_TEXT.into_iter().chain(contrast::TRACK_POWER_FILLS) {
            let colour = first.theme().colour(token);
            settings.colours.replace(token, colour);
        }
        theme = Theme::resolve(Mode::HighContrast, &settings)?;
    }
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
    let surfaces = SAFETY_TOKENS.map(|token| {
        if token == C::SafetyStopOnFill || can_be_read(&theme, token) {
            return None;
        }
        let state = if token == C::TrackPowerSymbolOff {
            C::StatusWarning
        } else {
            token
        };
        let (source, alternate) = if replaced.contains(&state) {
            (second, first)
        } else {
            (first, second)
        };
        let ground = source.theme().colour(C::SurfaceWindow);
        if !matches!(token, C::SafetyStopFill | C::StatusErrorText)
            && let Some(surface) = colours.window.opaque_rgb()
            && let Some(ink) = theme.colour(token).opaque_rgb()
            && let Some(other) = alternate.theme().colour(token).opaque_rgb()
            && let Some(backing) = ground.opaque_rgb()
            && let Some(symbol) = SymbolInk::resolve(surface, [ink, other], backing)
            && symbol.ink() == ink
            && symbol.backing().is_some()
        {
            return Some(SafetySurface::Symbol(symbol));
        }
        Some(SafetySurface::Fill(ground))
    });
    let theme = theme.with_system_surfaces(surfaces);
    for token in SAFETY_TOKENS {
        if !can_be_read(&theme, token) {
            return Err(ThemeError::Unreadable(token.name()));
        }
    }
    Ok(SystemContrast { theme, replaced })
}

#[cfg(test)]
mod tests;
