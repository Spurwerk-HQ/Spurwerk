// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The values that a theme gets from its base themes, because its own would hide a safety control
//! or a safety state (design system 02 §6).

use crate::colour::Colour;
use crate::contrast;
use crate::contrast::SAFETY_FILLS;
use crate::contrast::SAFETY_TOKENS;
use crate::error::ThemeError;
use crate::opposites;
use crate::opposites::COUNTERPARTS;
use crate::size_limits;
use crate::theme::Theme;
use crate::token::ColourToken;
use crate::token::LengthToken;
use crate::token::TextToken;
use crate::token_settings::TokenSettings;

/// A token whose value a theme cannot choose freely, because safety depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuardedToken {
    /// A colour that has to be read and told from others.
    Colour(ColourToken),
    /// A length between a smallest and a largest value.
    Length(LengthToken),
    /// A text style between a smallest and a largest size.
    Text(TextToken),
}

impl GuardedToken {
    /// The name as theme files write it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Colour(token) => token.name(),
            Self::Length(token) => token.name(),
            Self::Text(token) => token.name(),
        }
    }
}

/// Replaces values of a theme by those of its base themes.
struct Fallback<'a> {
    settings: &'a mut TokenSettings,
    theme: Theme,
    /// The nearest first.
    bases: &'a [&'a Theme],
    /// A further ink for words of an error.
    error_ink: Option<Colour>,
    replaced: Vec<GuardedToken>,
}

/// Gives every guarded token of `settings` whose value does not fit the one of the first theme of
/// `bases` where it does, and returns the resulting theme with the tokens replaced.
///
/// `bases` starts at the nearest and ends at the default theme. Where none of them has a legible
/// colour for the words of an error, they get `error_ink`.
///
/// # Errors
///
/// Returns [`ThemeError`] when a token has no value, its references do not end, or a safety colour
/// fits with the value of no base theme.
pub(crate) fn guard(
    settings: &mut TokenSettings,
    theme: Theme,
    bases: &[&Theme],
    error_ink: Option<Colour>,
) -> Result<(Theme, Vec<GuardedToken>), ThemeError> {
    let mut fallback = Fallback {
        settings,
        theme,
        bases,
        error_ink,
        replaced: Vec::new(),
    };
    fallback.replace_sizes()?;
    for token in SAFETY_TOKENS.into_iter().chain(COUNTERPARTS) {
        fallback.replace_colour(token, fits)?;
    }
    for fill in SAFETY_FILLS {
        fallback.replace_colour(fill, contrast::is_readable_ground)?;
    }
    // A surface that refers to a safety colour changes with it.
    match unfit_colour(&fallback.theme) {
        Some(token) => Err(ThemeError::Unreadable(token.name())),
        None => Ok((fallback.theme, fallback.replaced)),
    }
}

/// Whether every guarded token of `theme` fits, measured by the default theme `default`.
pub(crate) fn is_guarded(theme: &Theme, default: &Theme) -> bool {
    size_limits::unfit_length(theme, default).is_none()
        && size_limits::unfit_text_style(theme, default).is_none()
        && unfit_colour(theme).is_none()
}

fn unfit_colour(theme: &Theme) -> Option<ColourToken> {
    let mut tokens = SAFETY_TOKENS.into_iter().chain(COUNTERPARTS);
    tokens.find(|token| !fits(theme, *token, theme.colour(*token)))
}

/// Whether `colour` could stand for `token`: a safety colour has to be read, and it and its
/// counterparts have to be told apart.
fn fits(theme: &Theme, token: ColourToken, colour: Colour) -> bool {
    let is_visible = !SAFETY_TOKENS.contains(&token) || contrast::is_readable(theme, token, colour);
    is_visible && opposites::is_distinct(theme, token, colour)
}

impl Fallback<'_> {
    fn replace_colour(
        &mut self,
        token: ColourToken,
        fits: fn(&Theme, ColourToken, Colour) -> bool,
    ) -> Result<(), ThemeError> {
        if fits(&self.theme, token, self.theme.colour(token)) {
            return Ok(());
        }
        let error_ink = self
            .error_ink
            .filter(|_ink| token == ColourToken::StatusErrorText);
        let bases = self.bases.iter().map(|base| base.colour(token));
        let mut colours = bases.chain(error_ink);
        if let Some(colour) = colours.find(|colour| fits(&self.theme, token, *colour)) {
            self.settings.colours.replace(token, colour);
            self.note(GuardedToken::Colour(token))?;
        }
        Ok(())
    }

    /// Every base theme fits the ranges, so the nearest gives the value. A replaced token refers to
    /// no other, so each is replaced at most once.
    fn replace_sizes(&mut self) -> Result<(), ThemeError> {
        let (Some(nearest), Some(default)) = (self.bases.first(), self.bases.last()) else {
            return Ok(());
        };
        while let Some(token) = size_limits::unfit_length(&self.theme, default) {
            self.settings.lengths.replace(token, nearest.length(token));
            self.note(GuardedToken::Length(token))?;
        }
        while let Some(token) = size_limits::unfit_text_style(&self.theme, default) {
            let style = nearest.text_style(token);
            self.settings.text_styles.replace(token, style);
            self.note(GuardedToken::Text(token))?;
        }
        Ok(())
    }

    /// Takes the value just set for `token` into the theme.
    fn note(&mut self, token: GuardedToken) -> Result<(), ThemeError> {
        self.theme = Theme::resolve(self.theme.mode(), self.settings)?;
        self.replaced.push(token);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::GuardedToken;
    use crate::installed::InstalledTheme;
    use crate::installed::RefusedTheme;
    use crate::installed::default_theme;
    use crate::installed::install;
    use crate::test_pack::pack;
    use crate::token::ColourToken as C;
    use crate::token::LengthToken as L;
    use crate::token::TextToken;

    fn themes(tokens: &str) -> (Vec<InstalledTheme>, Vec<RefusedTheme>) {
        install(
            &default_theme().unwrap(),
            &[],
            vec![pack("own", "dark", tokens)],
        )
    }

    fn theme(tokens: &str) -> InstalledTheme {
        let (mut themes, refused) = themes(tokens);
        assert_eq!(refused, [], "{tokens}");
        themes.pop().unwrap()
    }

    #[test]
    fn the_safety_controls_keep_their_size() {
        let dark = default_theme().unwrap();
        for (group, name, token) in [
            ("space", "1", L::Space1),
            ("space", "2", L::Space2),
            ("space", "3", L::Space3),
            ("space", "4", L::Space4),
            ("size", "safety-min", L::SizeSafetyMin),
            ("size", "icon", L::SizeIcon),
            ("size", "icon-large", L::SizeIconLarge),
            ("stroke", "icon", L::StrokeIcon),
            ("stroke", "control", L::StrokeControl),
            ("stroke", "hairline", L::StrokeHairline),
            ("stroke", "focus", L::StrokeFocus),
            ("stroke", "selection-indicator", L::StrokeSelectionIndicator),
        ] {
            let default = dark.theme().length(token);
            for unfit in [0.0, default.get() * 0.9, default.get() * 2.1, 1000.0] {
                let theme = theme(&format!("[{group}]\n{name} = {unfit:?}\n"));
                assert_eq!(theme.theme().length(token), default, "{name} = {unfit}");
            }
            let larger = default.get() * 1.25;
            let theme = theme(&format!("[{group}]\n{name} = {larger:?}\n"));
            assert!((theme.theme().length(token).get() - larger).abs() < 1e-6);
        }
    }

    #[test]
    fn nothing_grows_until_it_pushes_the_safety_controls_out_of_the_window() {
        let dark = default_theme().unwrap();
        for (name, token) in [
            ("control", L::SizeControl),
            ("touch-target", L::SizeTouchTarget),
        ] {
            let huge = theme(&format!("[size]\n{name} = 1000\n"));
            assert_eq!(huge.theme().length(token), dark.theme().length(token));
            let small = theme(&format!("[size]\n{name} = 1\n"));
            assert!((small.theme().length(token).get() - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn text_styles_keep_their_size_too() {
        let dark = default_theme().unwrap();
        for (name, token, size, line) in [
            ("safety", TextToken::Safety, 12, 28),
            ("safety", TextToken::Safety, 20, 1000),
            ("safety", TextToken::Safety, 40, 40),
            ("body", TextToken::Body, 1000, 1000),
            ("body", TextToken::Body, 14, 1000),
        ] {
            let style =
                format!("face = \"sans\", weight = 600, size = {size}, line-height = {line}");
            let theme = theme(&format!("[type]\n{name} = {{ {style} }}\n"));
            let style = theme.theme().text_style(token);
            assert_eq!(style, dark.theme().text_style(token), "{size} {line}");
        }
    }

    #[test]
    fn a_length_that_follows_a_replaced_one_is_measured_again() {
        let dark = default_theme().unwrap();
        let theme = theme("[space]\n1 = \"space.4\"\n4 = 5\n");
        assert_eq!(theme.replaced().len(), 2);
        assert!(theme.is_safe());
        for token in [L::Space1, L::Space4] {
            assert_eq!(theme.theme().length(token), dark.theme().length(token));
        }
    }

    #[test]
    fn states_that_mean_opposites_look_different() {
        let dark = default_theme().unwrap();
        for (token, other) in [
            (C::ControlPanelOccupied, C::ControlPanelTrackFree),
            (C::ControlPanelUnknown, C::ControlPanelTrackFree),
            (C::ControlPanelShortCircuit, C::ControlPanelTrackFree),
            (C::ControlPanelSignalStop, C::ControlPanelSignalProceed),
            (C::ControlPanelSignalStop, C::ControlPanelSignalCaution),
            (C::ControlPanelSignalCaution, C::ControlPanelSignalProceed),
            (C::StatusError, C::StatusSuccess),
            (C::StatusWarning, C::StatusSuccess),
            (C::StatusErrorText, C::StatusSuccessText),
        ] {
            for (changed, kept) in [(token, other), (other, token)] {
                let (group, name) = changed.name().split_once('.').unwrap();
                let tokens = format!("[{group}]\n{name} = \"{}\"\n", kept.name());
                let theme = theme(&tokens);
                for token in [token, other] {
                    let expected = dark.theme().colour(token);
                    assert_eq!(theme.theme().colour(token), expected, "{tokens}");
                }
            }
        }
    }

    #[test]
    fn colours_that_only_look_alike_are_replaced_as_well() {
        let dark = default_theme().unwrap();
        for tokens in [
            "[control-panel]\noccupied = \"#767B83\"\n",
            "[control-panel]\nsignal-stop = \"#3DA36D\"\n",
            "[control-panel]\nsignal-proceed = \"#D5483D\"\n",
        ] {
            let theme = theme(tokens);
            for token in [
                C::ControlPanelOccupied,
                C::ControlPanelSignalStop,
                C::ControlPanelSignalProceed,
            ] {
                let expected = dark.theme().colour(token);
                assert_eq!(theme.theme().colour(token), expected, "{tokens}");
            }
        }
    }

    #[test]
    fn track_power_and_the_report_of_a_stop_stay_legible() {
        let dark = default_theme().unwrap();
        let hidden = "[text]\nprimary = \"#1E1E1E\"\n[status]\nwarning = \"#D6A11F\"\n[surface]\n\
                      sunken = \"#1E1E1E\"\nhover = \"#1E1E1E\"\npressed = \"#1E1E1E\"\n";
        let theme = theme(hidden);
        let replaced = [
            C::StopBandText,
            C::TrackPowerLabelRest,
            C::TrackPowerSymbolOn,
        ];
        for token in replaced {
            assert_eq!(theme.theme().colour(token), dark.theme().colour(token));
        }
        assert_eq!(theme.replaced(), replaced.map(GuardedToken::Colour));
        let fill = theme.theme().colour(C::TrackPowerFillRest);
        assert_eq!(fill, theme.theme().colour(C::SurfaceSunken));
    }

    #[test]
    fn the_report_of_a_stop_gets_the_fill_of_a_base_theme_when_nothing_can_be_read_on_its_own() {
        let dark = default_theme().unwrap();
        for fill in ["#E8E9EB", "#00000080"] {
            let theme = theme(&format!("[component.stop-band]\nfill = \"{fill}\"\n"));
            for token in [C::StopBandFill, C::StopBandText, C::StatusError] {
                assert_eq!(theme.theme().colour(token), dark.theme().colour(token));
            }
        }
    }

    #[test]
    fn track_power_gets_the_fill_of_a_base_theme_when_no_label_can_be_read_on_its_own() {
        let dark = default_theme().unwrap();
        for fill in ["#E8E9EB", "#00000080"] {
            let theme = theme(&format!(
                "[component.track-power]\nfill-rest = \"{fill}\"\n"
            ));
            for token in [C::TrackPowerFillRest, C::TrackPowerLabelRest] {
                assert_eq!(theme.theme().colour(token), dark.theme().colour(token));
            }
        }
    }
}
