// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lines and areas on a layer.

use super::ClassLayout;
use super::Name;
use super::Registration::First;
use super::Registration::WhenMet;
use super::Type::Byte;
use super::Type::CountedBytes;
use super::Type::Float;
use super::Type::Integer;
use super::Type::List;
use super::Type::Map;
use super::Type::Object;
use super::Type::OldShared;
use super::Type::Owned;
use super::Type::Pointer;
use super::Type::Set;
use super::Type::Shared;
use super::basics::COLOUR;
use super::basics::ELEMENT;
use super::basics::POINT;
use super::basics::POINT_WITH_HEIGHT;
use super::basics::RGB;
use super::class;
use super::derived;
use super::kept;
use super::passed;
use super::track::END;
use super::track::STEP;

/// How a line runs through one of its points.
static CORNER: ClassLayout = class("Corner", &[0], First, &[kept(Name::CornerStyle, Integer)]);

static PICTURE: ClassLayout = class(
    "Picture",
    &[0],
    First,
    &[
        passed(Byte).times(2),
        passed(Integer),
        passed(Float).times(2),
        passed(Byte),
        passed(Float),
        passed(Integer),
        passed(CountedBytes),
    ],
);

/// A line or an area on a layer.
pub(crate) static FREE_LINE: ClassLayout = derived(
    &ELEMENT,
    "Free line",
    &[3, 4, 5, 6, 7, 8, 10, 12],
    &[
        kept(Name::Base, Object(&ELEMENT)).since(5),
        passed(Integer).since(12),
        kept(Name::Points, List(&OldShared(&POINT))).since(7),
        kept(Name::Points, List(&OldShared(&POINT_WITH_HEIGHT))).until(6),
        kept(Name::IsClosed, Byte),
        kept(Name::LineColour, Object(&RGB)).since(12),
        kept(Name::Fill, Object(&RGB)).since(12),
        kept(Name::Alpha, Integer).since(12),
        kept(Name::LineColour, Object(&COLOUR)).since(8).until(10),
        kept(Name::Fill, Object(&COLOUR)).since(10).until(10),
        kept(Name::Red, Integer).until(7),
        kept(Name::Green, Integer).until(7),
        kept(Name::Blue, Integer).until(7),
        kept(Name::LineWidth, Float),
        kept(Name::Order, Float),
        kept(Name::FillRed, Integer).until(7),
        kept(Name::FillGreen, Integer).until(7),
        kept(Name::FillBlue, Integer).until(7),
        kept(
            Name::CornerStyles,
            Map(&[OldShared(&POINT), OldShared(&CORNER)]),
        )
        .since(7),
        passed(Byte).since(10),
        kept(
            Name::CornerStyles,
            Map(&[OldShared(&POINT_WITH_HEIGHT), OldShared(&CORNER)]),
        )
        .since(4)
        .until(6),
        kept(Name::Picture, OldShared(&PICTURE)).since(6),
    ],
);

/// What lines and areas have in common.
static OUTLINE: ClassLayout = class(
    "Outline",
    &[0, 1, 2, 3],
    WhenMet,
    &[
        kept(Name::Base, Object(&ELEMENT)),
        kept(Name::Points, List(&Owned(&POINT))).since(1),
        kept(Name::CornerStyles, Map(&[Pointer(&POINT), Object(&CORNER)])).since(1),
        kept(Name::Points, List(&OldShared(&POINT))).until(0),
        kept(
            Name::CornerStyles,
            Map(&[OldShared(&POINT), OldShared(&CORNER)]),
        )
        .until(0),
        kept(Name::Order, Float).until(2),
        passed(Integer),
    ],
);

static ROUND_CAPS: ClassLayout = class("Round caps", &[0], WhenMet, &[passed(Byte)]);

static LINE_COLOUR: ClassLayout = class(
    "Line colour",
    &[0],
    WhenMet,
    &[kept(Name::LineColour, Object(&RGB))],
);

static LINE_WIDTH: ClassLayout =
    class("Line width", &[0], WhenMet, &[kept(Name::LineWidth, Float)]);

static FILL: ClassLayout = class("Fill", &[0], WhenMet, &[kept(Name::Fill, Object(&RGB))]);

static OPACITY: ClassLayout = class(
    "Opacity",
    &[0, 1],
    WhenMet,
    &[
        kept(Name::Alpha, Byte).since(1),
        kept(Name::Alpha, Integer).until(0),
    ],
);

static LINE_STOP: ClassLayout = class(
    "Line stop",
    &[0],
    WhenMet,
    &[passed(Integer), passed(Float)],
);

static LINE_STOPS: ClassLayout = class(
    "Line stops",
    &[0],
    WhenMet,
    &[passed(Object(&LINE_STOP)).times(2)],
);

static DASH: ClassLayout = class(
    "Dash",
    &[0],
    WhenMet,
    &[kept(Name::IsDashed, Byte), passed(Float).times(2)],
);

static AREA_PICTURE: ClassLayout = class(
    "Area picture",
    &[0, 1, 2],
    WhenMet,
    &[
        kept(Name::Picture, Shared(&PICTURE)).since(1),
        passed(Byte).since(2),
        kept(Name::Picture, OldShared(&PICTURE)).until(0),
    ],
);

static TABLETOP_MARK: ClassLayout = class("Tabletop mark", &[0], WhenMet, &[passed(Byte)]);

static HEIGHT_CONTOUR_MARK: ClassLayout =
    class("Height contour mark", &[0], WhenMet, &[passed(Byte)]);

pub(crate) static MULTI_LINE: ClassLayout = derived(
    &ELEMENT,
    "CMultiLine",
    &[0, 2],
    &[
        kept(Name::Base, Object(&OUTLINE)),
        passed(Object(&ROUND_CAPS)),
        kept(Name::Base, Object(&LINE_COLOUR)),
        kept(Name::Base, Object(&LINE_WIDTH)),
        kept(Name::Base, Object(&OPACITY)),
        passed(Object(&LINE_STOPS)).since(2),
        kept(Name::Base, Object(&DASH)).since(2),
    ],
);

pub(crate) static SURFACE: ClassLayout = derived(
    &ELEMENT,
    "CSurface",
    &[0, 1, 2, 3],
    &[
        kept(Name::Base, Object(&OUTLINE)),
        passed(Object(&ROUND_CAPS)),
        kept(Name::Base, Object(&LINE_COLOUR)),
        kept(Name::Base, Object(&LINE_WIDTH)),
        kept(Name::Base, Object(&FILL)),
        kept(Name::Base, Object(&OPACITY)),
        kept(Name::Base, Object(&AREA_PICTURE)),
        passed(Object(&TABLETOP_MARK)).since(1).until(2),
        passed(Object(&HEIGHT_CONTOUR_MARK)).since(2).until(2),
    ],
);

pub(crate) static HEIGHT_CONTOUR: ClassLayout = derived(
    &ELEMENT,
    "CHeightContour",
    &[0],
    &[
        kept(Name::Base, Object(&OUTLINE)),
        passed(Object(&ROUND_CAPS)),
        kept(Name::Base, Object(&LINE_COLOUR)),
        kept(Name::Base, Object(&LINE_WIDTH)),
        kept(Name::Base, Object(&FILL)),
        kept(Name::Base, Object(&OPACITY)),
    ],
);

/// The top of a table, with the ends of track at its edge.
pub(crate) static TABLETOP: ClassLayout = derived(
    &ELEMENT,
    "CTabletop",
    &[0],
    &[
        kept(Name::Base, Object(&OUTLINE)),
        kept(Name::Base, Object(&FILL)),
        kept(Name::Base, Object(&OPACITY)),
        passed(Byte),
        passed(Set(&Owned(&END))),
        passed(Set(&Pointer(&END))),
        passed(Set(&Owned(&STEP))),
    ],
);
