// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The declared contrast pairs (design system 02 §4, 03 §11).

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;

use crate::colour::Colour;
use crate::manifest::Mode;
use crate::theme::Theme;
use crate::token::ColourToken;
use crate::token::ColourToken as C;

/// What the foreground of a pair is, which sets its minimum.
#[derive(Clone, Copy, Debug)]
enum PairKind {
    Text,
    NonText,
}

impl PairKind {
    /// The smallest ratio (WCAG 2.2, success criteria 1.4.3, 1.4.6 and 1.4.11).
    const fn minimum(self, level: Level) -> f64 {
        match (self, level) {
            (Self::Text, Level::Aaa) => 7.0,
            (Self::Text, Level::Aa) => 4.5,
            (Self::NonText, _) => 3.0,
        }
    }
}

/// A conformance level of WCAG 2.2.
#[derive(Clone, Copy, Debug)]
enum Level {
    Aa,
    Aaa,
}

impl Level {
    const fn of(mode: Mode) -> Self {
        match mode {
            Mode::HighContrast => Self::Aaa,
            Mode::Light | Mode::Dark => Self::Aa,
        }
    }
}

/// Colours that are drawn on each of the `backgrounds`.
struct Pairs {
    kind: PairKind,
    /// Tones drawn side by side, of which the better one counts.
    foreground: &'static [ColourToken],
    backgrounds: &'static [ColourToken],
}

const fn text(foreground: &'static [C], backgrounds: &'static [C]) -> Pairs {
    Pairs {
        kind: PairKind::Text,
        foreground,
        backgrounds,
    }
}

const fn non_text(foreground: &'static [C], backgrounds: &'static [C]) -> Pairs {
    Pairs {
        kind: PairKind::NonText,
        foreground,
        backgrounds,
    }
}

const PLAIN_SURFACES: &[C] = &[
    C::SurfaceWindow,
    C::SurfacePanel,
    C::SurfaceRaised,
    C::SurfaceSunken,
];
const PANEL: &[C] = &[C::SurfacePanel];
const CANVAS: &[C] = &[C::CanvasBackground];
const PANEL_OR_DIALOG: &[C] = &[C::SurfacePanel, C::DialogFill];
const STOP_BAND: &[C] = &[C::StopBandFill];
const TRACK_POWER: &[C] = &[
    C::TrackPowerFillRest,
    C::TrackPowerFillHover,
    C::TrackPowerFillPressed,
];
const BUTTON_FILLS: &[C] = &[C::ButtonFillRest, C::ButtonFillHover, C::ButtonFillPressed];

/// Every pair that the UI draws and that has a minimum.
const PAIRS: &[Pairs] = &[
    text(&[C::TextPrimary], PLAIN_SURFACES),
    text(
        &[C::TextPrimary],
        &[C::SurfaceHover, C::SurfacePressed, C::CanvasBackground],
    ),
    text(&[C::TextSecondary], PLAIN_SURFACES),
    text(&[C::TextSecondary], &[C::SurfaceHover, C::SurfacePressed]),
    text(&[C::TextLink], PLAIN_SURFACES),
    text(&[C::AccentOnFill], &[C::AccentFill]),
    text(&[C::SelectionOnFill], &[C::SelectionFill]),
    text(
        &[C::StatusErrorText],
        &[
            C::SurfacePanel,
            C::SurfaceRaised,
            C::SurfaceHover,
            C::SurfacePressed,
        ],
    ),
    text(&[C::StatusWarningText], PANEL),
    text(&[C::StatusSuccessText], PANEL),
    text(&[C::SafetyStopOnFill], &[C::SafetyStopFill]),
    non_text(
        &[C::BorderControl],
        &[C::SurfacePanel, C::SurfaceRaised, C::SurfaceSunken],
    ),
    non_text(
        &[C::AccentEdge],
        &[C::SurfacePanel, C::SurfaceRaised, C::CanvasBackground],
    ),
    non_text(
        &[C::SelectionIndicator],
        &[C::SurfacePanel, C::CanvasBackground],
    ),
    non_text(
        &[C::FocusRing, C::FocusInner],
        &[
            C::SurfacePanel,
            C::SurfaceRaised,
            C::AccentFill,
            C::SelectionFill,
            C::CanvasBackground,
        ],
    ),
    non_text(&[C::StatusError], &[C::SurfacePanel, C::SurfaceRaised]),
    non_text(&[C::StatusWarning], &[C::SurfacePanel, C::SurfaceSunken]),
    non_text(&[C::StatusSuccess], PANEL),
    non_text(&[C::SafetyStopFill], PANEL),
    non_text(&[C::CanvasPolarityA], CANVAS),
    non_text(&[C::CanvasPolarityB], CANVAS),
    non_text(&[C::ControlPanelTrackFree], CANVAS),
    non_text(&[C::ControlPanelRoute], CANVAS),
    non_text(&[C::ControlPanelOccupied], CANVAS),
    non_text(&[C::ControlPanelUnknown], CANVAS),
    non_text(&[C::ControlPanelShortCircuit], CANVAS),
    non_text(&[C::ControlPanelSignalStop], CANVAS),
    non_text(&[C::ControlPanelSignalProceed], CANVAS),
    non_text(&[C::ControlPanelSignalCaution], CANVAS),
    text(&[C::ButtonLabelRest], BUTTON_FILLS),
    text(&[C::ButtonDestructiveLabelRest], BUTTON_FILLS),
    text(&[C::ButtonPrimaryLabelRest], &[C::ButtonPrimaryFillRest]),
    non_text(&[C::ButtonBorderRest], PANEL_OR_DIALOG),
    non_text(&[C::ButtonPrimaryBorderRest], PANEL_OR_DIALOG),
    non_text(&[C::ButtonDestructiveBorderRest], PANEL_OR_DIALOG),
    text(&[C::TextPrimary], &[C::MenuFill, C::MenuItemFillHover]),
    text(&[C::MenuShortcut], &[C::MenuFill, C::MenuItemFillHover]),
    non_text(&[C::MenuBorder], PANEL),
    text(&[C::FieldText], &[C::FieldFillRest]),
    text(&[C::FieldHint], PANEL_OR_DIALOG),
    non_text(&[C::FieldBorderRest], PANEL_OR_DIALOG),
    non_text(&[C::FieldBorderHover], PANEL_OR_DIALOG),
    non_text(&[C::FieldBorderError], PANEL_OR_DIALOG),
    non_text(&[C::CheckBoxRest], PANEL_OR_DIALOG),
    non_text(&[C::CheckMark], &[C::CheckFillChecked]),
    text(&[C::ToggleLabelOn], &[C::ToggleFillOn]),
    non_text(&[C::ToggleBorderOn], PANEL_OR_DIALOG),
    non_text(&[C::RadioCircleRest], PANEL_OR_DIALOG),
    non_text(&[C::RadioDot], PANEL_OR_DIALOG),
    non_text(&[C::SliderFill], &[C::SliderTrack]),
    non_text(
        &[C::SliderThumb],
        &[C::SliderTrack, C::SurfacePanel, C::DialogFill],
    ),
    non_text(&[C::SliderBorder], PANEL_OR_DIALOG),
    non_text(&[C::ThrottleValueRest], &[C::ThrottleTrackRest]),
    non_text(
        &[C::ThrottleThumbRest],
        &[C::ThrottleTrackRest, C::SurfacePanel],
    ),
    text(&[C::ThrottleReadout], PANEL),
    text(&[C::TabLabelRest], PANEL_OR_DIALOG),
    text(&[C::TabLabelSelected], PANEL_OR_DIALOG),
    non_text(&[C::TabBarSelected], PANEL_OR_DIALOG),
    text(&[C::TextPrimary], &[C::DialogFill]),
    non_text(&[C::DialogBorder], PANEL),
    text(&[C::TextPrimary], &[C::TableRowHover]),
    text(&[C::TableTextSelected], &[C::TableRowSelected]),
    text(&[C::TableHeader], PANEL_OR_DIALOG),
    non_text(&[C::TableIndicator], PANEL),
    text(&[C::StopBandText], STOP_BAND),
    non_text(
        &[C::StatusError, C::StatusWarning, C::StatusSuccess],
        STOP_BAND,
    ),
    text(&[C::TrackPowerLabelRest], TRACK_POWER),
    non_text(
        &[C::TrackPowerSymbolOn, C::TrackPowerSymbolOff],
        TRACK_POWER,
    ),
    non_text(
        &[C::TrackPowerBorderRest],
        &[C::SurfacePanel, C::TrackPowerFillRest],
    ),
];

/// The colours of the emergency stop and its report, track power, errors, occupied track, short
/// circuits and signals at stop, which a theme cannot make unreadable (design system 03 §7).
///
/// A colour comes after those that it is drawn on.
pub(crate) const SAFETY_TOKENS: [ColourToken; 13] = [
    C::SafetyStopFill,
    C::SafetyStopOnFill,
    C::StatusWarning,
    C::StatusError,
    C::StatusErrorText,
    C::ControlPanelOccupied,
    C::ControlPanelShortCircuit,
    C::ControlPanelSignalStop,
    C::StopBandText,
    C::TrackPowerLabelRest,
    C::TrackPowerSymbolOn,
    C::TrackPowerSymbolOff,
    C::TrackPowerBorderRest,
];

/// The grounds that only safety controls have, below their labels and symbols.
pub(crate) const SAFETY_FILLS: [ColourToken; 4] = [
    C::StopBandFill,
    C::TrackPowerFillRest,
    C::TrackPowerFillHover,
    C::TrackPowerFillPressed,
];

/// Whether `colour` could stand for `token` in `theme`, by level AA.
pub(crate) fn is_readable(theme: &Theme, token: ColourToken, colour: Colour) -> bool {
    margin_at(Level::Aa, theme, token, colour) >= 1.0
}

/// The contrast that `colour` has at least where `theme` draws `token`, as a multiple of the
/// smallest one allowed there.
pub(crate) fn margin(theme: &Theme, token: ColourToken, colour: Colour) -> f64 {
    margin_at(Level::of(theme.mode()), theme, token, colour)
}

fn margin_at(level: Level, theme: &Theme, token: ColourToken, colour: Colour) -> f64 {
    let pairs = PAIRS.iter().filter(|one| one.foreground.contains(&token));
    let margins = pairs.flat_map(|pairs| {
        let minimum = pairs.kind.minimum(level);
        let grounds = pairs.backgrounds.iter();
        grounds.map(move |ground| {
            let background = theme
                .safety_surface(token)
                .unwrap_or_else(|| theme.colour(*ground));
            colour.contrast_on(background) / minimum
        })
    });
    margins.fold(f64::INFINITY, f64::min)
}

/// Whether every safety colour of `theme` that is drawn on `token` could be read there if `token`
/// had the value `colour`, by level AA.
pub(crate) fn is_readable_ground(theme: &Theme, token: ColourToken, colour: Colour) -> bool {
    let mut pairs = PAIRS.iter().filter(|one| one.backgrounds.contains(&token));
    pairs.all(|pairs| {
        let minimum = pairs.kind.minimum(Level::Aa);
        let mut tones = pairs.foreground.iter().map(|tone| theme.colour(*tone));
        tones.all(|tone| tone.contrast_on(colour) >= minimum)
    })
}

/// A pair of colours that is too hard to tell apart.
#[derive(Clone, Debug, PartialEq)]
pub struct ContrastProblem {
    /// The colours drawn on the background, of which the better one was measured.
    pub foreground: &'static [ColourToken],
    /// The colour below them.
    pub background: ColourToken,
    /// The measured ratio.
    pub ratio: f64,
    /// The smallest ratio allowed.
    pub minimum: f64,
}

impl Display for ContrastProblem {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let foreground: Vec<_> = self.foreground.iter().map(|token| token.name()).collect();
        write!(
            formatter,
            "{} on {}: {:.2} instead of at least {}",
            foreground.join(" or "),
            self.background.name(),
            self.ratio,
            self.minimum
        )
    }
}

/// Measures every declared pair and returns those below their minimum.
#[must_use]
pub fn check_contrast(theme: &Theme) -> Vec<ContrastProblem> {
    let mut problems = Vec::new();
    for pairs in PAIRS {
        let minimum = pairs.kind.minimum(Level::of(theme.mode()));
        for background in pairs.backgrounds {
            let ground = theme.colour(*background);
            let ratios = pairs.foreground.iter().map(|token| {
                let behind = theme.safety_surface(*token).unwrap_or(ground);
                theme.colour(*token).contrast_on(behind)
            });
            let ratio = ratios.fold(0.0, f64::max);
            if ratio < minimum {
                problems.push(ContrastProblem {
                    foreground: pairs.foreground,
                    background: *background,
                    ratio,
                    minimum,
                });
            }
        }
    }
    problems
}
