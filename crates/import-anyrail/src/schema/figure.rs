// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The figures that draw a part.

use super::ClassLayout;
use super::Field;
use super::Name;
use super::Registration::First;
use super::Registration::WhenMet;
use super::Type::Byte;
use super::Type::Float;
use super::Type::Integer;
use super::Type::List;
use super::Type::Object;
use super::Type::Set;
use super::Type::Text;
use super::basics::COLOUR;
use super::basics::POINT;
use super::basics::POINT_WITH_HEIGHT;
use super::class;
use super::kept;
use super::passed;

static TAGS: ClassLayout = class(
    "Tags",
    &[0, 1],
    WhenMet,
    &[passed(Set(&Text)).since(1), passed(Text).until(0)],
);

/// What the figures of a part have in common from some version on.
static FIGURE: ClassLayout = class(
    "Figure",
    &[0],
    WhenMet,
    &[
        kept(Name::Order, Integer),
        passed(Float),
        kept(Name::LineWidth, Float),
        kept(Name::LineColour, Object(&COLOUR)),
        passed(Object(&TAGS)),
    ],
);

pub(super) static LINE: ClassLayout = class(
    "Line",
    &[1, 2, 3],
    First,
    &[
        kept(Name::Order, Integer),
        kept(Name::Start, Object(&POINT)),
        kept(Name::End, Object(&POINT)),
        passed(Float),
        kept(Name::LineWidth, Float),
        kept(Name::LineColour, Object(&COLOUR)).since(2),
        passed(Object(&TAGS)).since(3),
    ],
);

pub(super) static ARC: ClassLayout = class(
    "Arc",
    &[0, 1, 2, 4],
    First,
    &[
        kept(Name::Base, Object(&FIGURE)).since(4),
        kept(Name::Order, Integer).until(2),
        kept(Name::Start, Object(&POINT)),
        kept(Name::Direction, Float),
        kept(Name::Radius, Float),
        kept(Name::Sweep, Float),
        passed(Float).until(2),
        kept(Name::LineWidth, Float).until(2),
        kept(Name::LineColour, Object(&COLOUR)).until(2),
        kept(Name::IsDashed, Byte).since(1),
        passed(Float).since(1),
        passed(Float).since(4),
        passed(Object(&TAGS)).since(2).until(2),
    ],
);

pub(super) static POLYGON: ClassLayout = class(
    "Polygon",
    &[0, 1, 2, 3, 4, 5],
    First,
    &[
        kept(Name::Base, Object(&FIGURE)).since(4),
        kept(Name::Points, List(&Object(&POINT))).since(4),
        kept(Name::Order, Integer).until(3),
        kept(Name::Points, List(&Object(&POINT_WITH_HEIGHT))).until(3),
        kept(Name::IsClosed, Byte),
        kept(Name::LineWidth, Float).until(3),
        kept(Name::LineColour, Object(&COLOUR)).since(1).until(3),
        kept(Name::Red, Integer).until(0),
        kept(Name::Green, Integer).until(0),
        kept(Name::Blue, Integer).until(0),
        kept(Name::Alpha, Integer).until(0),
        kept(Name::IsFilled, Byte),
        kept(Name::Fill, Object(&COLOUR)).since(1),
        kept(Name::IsDashed, Byte).since(2),
        passed(Float).since(2),
        passed(Float).since(5),
        passed(Object(&TAGS)).since(3).until(3),
        kept(Name::FillRed, Integer).until(0),
        kept(Name::FillGreen, Integer).until(0),
        kept(Name::FillBlue, Integer).until(0),
        kept(Name::FillAlpha, Integer).until(0),
    ],
);

/// The fields of a figure between two corners that is turned about its middle. `radii` is how
/// many numbers tell the rounding of its corners.
const fn between_corners(radii: usize) -> [Field; 21] {
    [
        kept(Name::Base, Object(&FIGURE)).since(3),
        kept(Name::Start, Object(&POINT)).since(3),
        kept(Name::End, Object(&POINT)).since(3),
        kept(Name::Order, Integer).until(2),
        kept(Name::Start, Object(&POINT_WITH_HEIGHT)).until(2),
        kept(Name::End, Object(&POINT_WITH_HEIGHT)).until(2),
        kept(Name::CornerRadius, Float).times(radii),
        kept(Name::Rotation, Float),
        kept(Name::LineWidth, Float).until(2),
        kept(Name::LineColour, Object(&COLOUR)).since(1).until(2),
        kept(Name::Red, Integer).until(0),
        kept(Name::Green, Integer).until(0),
        kept(Name::Blue, Integer).until(0),
        kept(Name::Alpha, Integer).until(0),
        kept(Name::IsFilled, Byte),
        kept(Name::Fill, Object(&COLOUR)).since(1),
        passed(Object(&TAGS)).since(2).until(2),
        kept(Name::FillRed, Integer).until(0),
        kept(Name::FillGreen, Integer).until(0),
        kept(Name::FillBlue, Integer).until(0),
        kept(Name::FillAlpha, Integer).until(0),
    ]
}

pub(super) static ELLIPSE: ClassLayout =
    class("Ellipse", &[0, 1, 2, 3], First, &between_corners(0));

pub(crate) static RECTANGLE: ClassLayout =
    class("Rectangle", &[0, 1, 2, 3], First, &between_corners(1));
