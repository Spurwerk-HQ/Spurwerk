// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The colours and lines that figures are drawn with.

use spwk_shared_kernel::api::Length;
use spwk_track::api::Colour;
use spwk_track::api::DrawingLook;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;

use crate::geometry;
use crate::schema::Name;
use crate::value::Node;

/// The opacity of a colour that lets nothing through.
const OPAQUE: i32 = 255;

/// How a line or an area is coloured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Paint {
    /// Nothing can be seen.
    None,
    Opaque(Option<Colour>),
    /// What lies below shines through.
    Transparent(Option<Colour>),
}

impl Paint {
    /// The colour of the lines of a figure.
    pub(crate) fn of_line(figure: Node<'_>) -> Self {
        let own = [Name::Red, Name::Green, Name::Blue, Name::Alpha];
        Self::read(figure, Name::LineColour, own)
    }

    /// The colour of the area within the lines.
    pub(crate) fn of_area(figure: Node<'_>) -> Self {
        let own = [
            Name::FillRed,
            Name::FillGreen,
            Name::FillBlue,
            Name::FillAlpha,
        ];
        Self::read(figure, Name::Fill, own)
    }

    /// The colour with the opacity of a whole line or area.
    pub(crate) const fn with_opacity(self, opacity: Option<i32>) -> Self {
        match (self, opacity) {
            (_, Some(0)) => Self::None,
            (Self::Opaque(colour), Some(..OPAQUE)) => Self::Transparent(colour),
            (paint, _) => paint,
        }
    }

    fn read(figure: Node<'_>, name: Name, own: [Name; 4]) -> Self {
        let [red, green, blue, alpha] = own;
        let parts = [red, green, blue].map(|part| figure.whole(part));
        let (parts, alpha) = figure
            .object(name)
            .map_or((parts, figure.whole(alpha)), |colour| {
                let parts = [Name::Red, Name::Green, Name::Blue];
                (
                    parts.map(|part| colour.whole(part)),
                    colour.whole(Name::Alpha),
                )
            });
        let [red, green, blue] = parts.map(|part| part.and_then(|part| u8::try_from(part).ok()));
        let colour = red.zip(green).zip(blue);
        let colour = colour.map(|((red, green), blue)| Colour([red, green, blue]));
        Self::Opaque(colour).with_opacity(alpha)
    }

    pub(crate) const fn is_seen(self) -> bool {
        !matches!(self, Self::None)
    }

    /// The colour; `None` for the usual one.
    pub(crate) const fn colour(self) -> Option<Colour> {
        match self {
            Self::None => None,
            Self::Opaque(colour) | Self::Transparent(colour) => colour,
        }
    }
}

/// How the lines of a figure look. A line without a width is as thin as can be seen.
pub(crate) fn line(figure: Node<'_>, paint: Paint) -> DrawingLook {
    let width = figure.number(Name::LineWidth).map(geometry::length);
    let width = width.filter(|width| *width > Length::ZERO);
    DrawingLook {
        colour: paint.colour(),
        width: width.map_or(LineWidth::Usual, LineWidth::Real),
        line: if figure.is_on(Name::IsDashed) {
            LineType::Dashed
        } else {
            LineType::Solid
        },
        is_filled: false,
    }
}

/// Whether the outline of an area has a width; one without is not drawn.
pub(crate) fn has_width(figure: Node<'_>) -> bool {
    figure
        .number(Name::LineWidth)
        .is_none_or(|width| width > 0.0)
}
