// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines that vehicles run on, their ends and the ways along them.

use super::ClassLayout;
use super::Name;
use super::Registration::First;
use super::Registration::WhenMet;
use super::Type::Byte;
use super::Type::Float;
use super::Type::Integer;
use super::Type::List;
use super::Type::Object;
use super::Type::OldShared;
use super::Type::Owned;
use super::Type::Pointer;
use super::Type::Set;
use super::Type::Text;
use super::Type::WideText;
use super::basics::COLOUR;
use super::basics::POINT;
use super::basics::POINT_WITH_HEIGHT;
use super::class;
use super::derived;
use super::kept;
use super::part::PART;
use super::passed;

pub(crate) static END: ClassLayout = derived(
    &POINT_WITH_HEIGHT,
    "End",
    &[2, 3, 4],
    &[
        kept(Name::Position, Object(&POINT_WITH_HEIGHT)),
        kept(Name::Direction, Float),
        passed(Text).since(4),
        passed(WideText).since(3).until(3),
        passed(Text).until(2),
        passed(Byte),
    ],
);

pub(crate) static BUFFER_END: ClassLayout = derived(
    &END,
    "CBufferEndPoint",
    &[0],
    &[kept(Name::Base, Object(&END))],
);

pub(crate) static GAP_END: ClassLayout = derived(
    &END,
    "CRailGapEndPoint",
    &[0],
    &[kept(Name::Base, Object(&END))],
);

pub(crate) static TRANSFER_TABLE_END: ClassLayout = derived(
    &END,
    "CTransferTableEndPoint",
    &[0],
    &[kept(Name::Base, Object(&END))],
);

static RAILS: ClassLayout = class(
    "Rails",
    &[0, 1],
    WhenMet,
    &[
        passed(Integer).times(2),
        passed(Float).since(1),
        passed(Integer),
        passed(List(&Float)).since(1),
    ],
);

static BED: ClassLayout = class(
    "Bed",
    &[0, 1],
    WhenMet,
    &[
        passed(Integer).since(1),
        passed(Object(&COLOUR)).since(1),
        passed(Float).times(3),
    ],
);

static SLEEPERS: ClassLayout = class(
    "Sleepers",
    &[0, 1],
    WhenMet,
    &[
        passed(Byte).since(1),
        passed(Float).times(2),
        passed(Float).since(1),
        passed(Float).times(2),
        passed(Object(&COLOUR)).since(1),
    ],
);

static PILLARS: ClassLayout = class(
    "Pillars",
    &[0],
    WhenMet,
    &[
        passed(Integer),
        passed(List(&Float)),
        passed(Float),
        passed(Object(&COLOUR)),
    ],
);

/// A plan that holds one is refused.
static HEIGHT_ALONG_TRACK: ClassLayout = class("Height along track", &[], WhenMet, &[]);

/// What every line of track has.
pub(crate) static TRACK: ClassLayout = class(
    "Track",
    &[0, 1, 3, 4, 5],
    WhenMet,
    &[
        passed(Byte).since(1).until(3),
        kept(Name::Gauge, Float).since(1),
        passed(Integer).since(1).until(3),
        kept(Name::Scale, Text).since(1),
        passed(Object(&RAILS)).since(4),
        passed(Text).since(1).until(1),
        passed(Object(&BED)).since(1),
        passed(Object(&SLEEPERS)).since(1),
        passed(Object(&PILLARS)).since(5),
        passed(Set(&Object(&HEIGHT_ALONG_TRACK))).since(5),
    ],
);

pub(crate) static STRAIGHT: ClassLayout = derived(
    &TRACK,
    "Straight",
    &[2, 3, 4, 5, 6, 9, 10],
    &[
        kept(Name::Base, Object(&TRACK)).since(5),
        kept(Name::Start, Object(&POINT)).since(6),
        kept(Name::End, Object(&POINT)).since(6),
        kept(Name::Start, Object(&POINT_WITH_HEIGHT)).until(5),
        kept(Name::End, Object(&POINT_WITH_HEIGHT)).until(5),
        kept(Name::Gauge, Float).until(6),
        passed(Float).since(3).until(6),
        passed(Byte).since(4).until(6),
        passed(Float).times(3),
        passed(Pointer(&END)).since(10),
        passed(Owned(&END)).since(9).until(9),
        passed(Owned(&POINT)).since(9),
        passed(OldShared(&END)).until(6),
        passed(OldShared(&POINT)).since(6).until(6),
    ],
);

/// An arc from its start: the direction there and the angle that it turns by.
pub(crate) static CURVE: ClassLayout = derived(
    &TRACK,
    "Curve",
    &[1, 2, 3, 4, 5, 6],
    &[
        kept(Name::Base, Object(&TRACK)).since(4),
        kept(Name::Start, Object(&POINT)).since(5),
        kept(Name::Start, Object(&POINT_WITH_HEIGHT)).until(4),
        kept(Name::Direction, Float),
        kept(Name::Radius, Float),
        kept(Name::Sweep, Float),
        kept(Name::Gauge, Float).until(5),
        passed(Float).since(2).until(5),
        passed(Float),
        passed(Byte).since(3).until(5),
    ],
);

/// A cubic curve by its control points.
pub(crate) static BEND: ClassLayout = derived(
    &TRACK,
    "Bend",
    &[1, 2],
    &[
        kept(Name::Base, Object(&TRACK)),
        kept(Name::Points, List(&Object(&POINT))),
        kept(Name::Gauge, Float).until(1),
        passed(Float).until(1),
        passed(Byte).until(1),
    ],
);

/// A stretch without rails between two pieces of track.
pub(crate) static GAP: ClassLayout = derived(
    &TRACK,
    "Gap",
    &[2, 3, 10],
    &[
        kept(Name::Base, Object(&TRACK)),
        kept(Name::Start, Object(&POINT)).since(10),
        kept(Name::End, Object(&POINT)).since(10),
        kept(Name::Start, Object(&POINT_WITH_HEIGHT)).until(3),
        kept(Name::End, Object(&POINT_WITH_HEIGHT)).until(3),
        passed(Byte).times(2),
        passed(Byte).since(3),
        passed(Byte),
    ],
);

/// Flexible track: a cubic curve between two ends. Up to version 7 its first and last control
/// points are the ends.
pub(crate) static FLEX: ClassLayout = derived(
    &TRACK,
    "Flex",
    &[2, 3, 4, 5, 6, 7, 10, 11, 12, 13],
    &[
        kept(Name::Base, Object(&TRACK)).since(6),
        kept(Name::Start, Pointer(&END)).since(12),
        kept(Name::End, Pointer(&END)).since(12),
        kept(Name::Start, Owned(&END)).since(10).until(11),
        kept(Name::End, Owned(&END)).since(10).until(11),
        kept(Name::ControlPoints, List(&Owned(&POINT))).since(10),
        passed(Pointer(&END)).times(2).since(12),
        kept(Name::Start, OldShared(&END)).until(7),
        kept(Name::FirstControl, OldShared(&POINT_WITH_HEIGHT)).until(6),
        kept(Name::SecondControl, OldShared(&POINT_WITH_HEIGHT)).until(6),
        kept(Name::End, OldShared(&END)).until(7),
        kept(Name::ControlPoints, List(&OldShared(&POINT)))
            .since(7)
            .until(7),
        passed(Owned(&END)).times(2).since(10).until(11),
        kept(Name::Gauge, Float).until(7),
        passed(Float).since(4).until(7),
        passed(Byte).since(5).until(7),
        passed(OldShared(&END)).times(2).until(7),
        passed(Float).times(2),
        passed(Float).times(3).since(3),
        passed(Integer).since(3),
        passed(Byte).since(11),
    ],
);

static ROUTE_SEGMENT: ClassLayout = class("Route segment", &[0], WhenMet, &[]);

/// The part of a line that a way runs along: centimetres on a straight, radians on a curve and
/// 0 to 1 on a cubic curve. It runs backwards where the end is the smaller number.
pub(crate) static TRACK_SEGMENT: ClassLayout = derived(
    &ROUTE_SEGMENT,
    "CTrackSegment",
    &[0, 1, 2, 3],
    &[
        passed(Object(&ROUTE_SEGMENT)).since(3),
        kept(Name::Track, Pointer(&TRACK)).since(1),
        kept(Name::Track, OldShared(&TRACK)).until(0),
        kept(Name::From, Float),
        kept(Name::To, Float),
        passed(Byte).since(2),
    ],
);

static ROUTE: ClassLayout = class(
    "Route",
    &[0],
    First,
    &[
        kept(Name::Segments, List(&Owned(&ROUTE_SEGMENT))),
        passed(Byte).times(2),
    ],
);

/// A way through a part from one end to another.
pub(crate) static STEP: ClassLayout = class(
    "Step",
    &[0, 1, 2, 3],
    First,
    &[
        passed(Pointer(&super::basics::ELEMENT)).since(2),
        kept(Name::From, Pointer(&END)).since(2),
        kept(Name::To, Pointer(&END)).since(2),
        kept(Name::Route, Owned(&ROUTE)).since(3),
        kept(Name::From, OldShared(&END)).until(1),
        kept(Name::To, OldShared(&END)).until(1),
        kept(Name::Segments, List(&Object(&TRACK_SEGMENT))).until(2),
        passed(Byte).until(2),
        passed(Byte).since(1).until(2),
    ],
);

/// A rail joint between the ends of two parts.
pub(crate) static CONNECTION: ClassLayout = class(
    "Connection",
    &[1, 3],
    First,
    &[
        kept(Name::StartPart, Pointer(&super::basics::ELEMENT)).since(3),
        kept(Name::Start, Pointer(&END)).since(3),
        kept(Name::EndPart, Pointer(&super::basics::ELEMENT)).since(3),
        kept(Name::End, Pointer(&END)).since(3),
        kept(Name::StartPart, OldShared(&PART)).until(1),
        kept(Name::Start, OldShared(&END)).until(1),
        kept(Name::EndPart, OldShared(&PART)).until(1),
        kept(Name::End, OldShared(&END)).until(1),
        kept(Name::Insulated, Byte),
    ],
);
