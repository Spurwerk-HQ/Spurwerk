// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How far the sizes of a theme may differ from those of the default theme, so that the safety
//! controls stay legible and inside the smallest window (design system 05 §9).

use crate::theme::Theme;
use crate::token::LengthToken;
use crate::token::LengthToken as L;
use crate::token::TextToken;
use crate::value::Dip;

/// The largest size and space of a safety control, as a multiple of the default.
const LARGEST_IN_SAFETY_CONTROLS: f32 = 1.5;

/// The largest value of every other length and text, as a multiple of the default.
const LARGEST_ELSEWHERE: f32 = 2.0;

/// The multiples of its default that a value may have.
#[derive(Clone, Copy)]
struct Range {
    smallest: f32,
    largest: f32,
}

impl Range {
    /// What the safety controls take up in the window.
    const SAFETY_SIZE: Self = Self {
        smallest: 1.0,
        largest: LARGEST_IN_SAFETY_CONTROLS,
    };
    /// The lines that the safety controls are drawn with.
    const SAFETY_LINE: Self = Self {
        smallest: 1.0,
        largest: LARGEST_ELSEWHERE,
    };
    /// What only takes up room around them.
    const OTHER: Self = Self {
        smallest: 0.0,
        largest: LARGEST_ELSEWHERE,
    };

    fn holds(self, value: Dip, default: Dip) -> bool {
        let default = default.get();
        (default * self.smallest..=default * self.largest).contains(&value.get())
    }
}

/// The range of `token`, or `None` for a length that takes up no room.
const fn range_of(token: LengthToken) -> Option<Range> {
    match token {
        L::Space1
        | L::Space2
        | L::Space3
        | L::Space4
        | L::SizeSafetyMin
        | L::SizeIcon
        | L::SizeIconLarge => Some(Range::SAFETY_SIZE),
        L::StrokeHairline
        | L::StrokeControl
        | L::StrokeFocus
        | L::StrokeSelectionIndicator
        | L::StrokeIcon => Some(Range::SAFETY_LINE),
        L::Space6
        | L::Space8
        | L::SizeControl
        | L::SizeRowDense
        | L::SizeTargetMin
        | L::SizeTouchTarget
        | L::SizePanelCell
        | L::SizeHandle
        | L::SizeIconSmall
        | L::StrokeHover
        | L::StrokeContrastBorder => Some(Range::OTHER),
        L::RadiusControl | L::RadiusNone => None,
    }
}

/// The token whose default the limits of `token` are multiples of: that of a similar line for one that
/// the default theme does not draw.
fn yardstick(token: LengthToken) -> LengthToken {
    if token == L::StrokeHover {
        L::StrokeContrastBorder
    } else {
        token
    }
}

/// The first length of `theme` outside its range, measured by the default theme `default`.
pub(crate) fn unfit_length(theme: &Theme, default: &Theme) -> Option<LengthToken> {
    let is_unfit = |token: &LengthToken| {
        let range = range_of(*token);
        let default = default.length(yardstick(*token));
        range.is_some_and(|range| !range.holds(theme.length(*token), default))
    };
    LengthToken::ALL.iter().copied().find(is_unfit)
}

/// The first text style of `theme` outside its range, measured by the default theme `default`.
pub(crate) fn unfit_text_style(theme: &Theme, default: &Theme) -> Option<TextToken> {
    let is_unfit = |token: &TextToken| {
        let range = if *token == TextToken::Safety {
            Range::SAFETY_SIZE
        } else {
            Range::OTHER
        };
        let (style, default) = (theme.text_style(*token), default.text_style(*token));
        !range.holds(style.size, default.size)
            || !range.holds(style.line_height, default.line_height)
    };
    TextToken::ALL.iter().copied().find(is_unfit)
}
