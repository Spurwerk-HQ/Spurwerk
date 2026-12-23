// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The declared contrast pairs (design system 02 §4, 03 §11).

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;

use crate::pack::Mode;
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
    /// The smallest ratio, after WCAG 2.2 level AA and level AAA for text under high contrast.
    fn minimum(self, mode: Mode) -> f64 {
        match (self, mode) {
            (Self::Text, Mode::HighContrast) => 7.0,
            (Self::Text, Mode::Light | Mode::Dark) => 4.5,
            (Self::NonText, _) => 3.0,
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
    text(&[C::TabLabelRest], PANEL_OR_DIALOG),
    text(&[C::TabLabelSelected], PANEL_OR_DIALOG),
    non_text(&[C::TabBarSelected], PANEL_OR_DIALOG),
    text(&[C::TextPrimary], &[C::DialogFill]),
    non_text(&[C::DialogBorder], PANEL),
];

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
        let minimum = pairs.kind.minimum(theme.mode());
        for background in pairs.backgrounds {
            let ground = theme.colour(*background);
            let ratios = pairs
                .foreground
                .iter()
                .map(|token| theme.colour(*token).contrast(ground));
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
