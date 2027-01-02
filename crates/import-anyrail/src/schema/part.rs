// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Parts: track pieces, buildings, trees and whatever else a library offers.

use super::ClassLayout;
use super::Name;
use super::Registration::First;
use super::Registration::WhenMet;
use super::Type::Byte;
use super::Type::Float;
use super::Type::Integer;
use super::Type::List;
use super::Type::Map;
use super::Type::Object;
use super::Type::OldShared;
use super::Type::Owned;
use super::Type::Pair;
use super::Type::Pointer;
use super::Type::Set;
use super::Type::Shared;
use super::Type::Text;
use super::Type::WideText;
use super::basics::ELEMENT;
use super::basics::POINT_WITH_HEIGHT;
use super::class;
use super::derived;
use super::figure::ARC;
use super::figure::ELLIPSE;
use super::figure::LINE;
use super::figure::POLYGON;
use super::figure::RECTANGLE;
use super::kept;
use super::passed;
use super::plan::SECTION_INFO;
use super::track::BEND;
use super::track::CURVE;
use super::track::END;
use super::track::FLEX;
use super::track::GAP;
use super::track::STEP;
use super::track::STRAIGHT;

static REDRAW_AREA: ClassLayout = class(
    "Redraw area",
    &[1],
    WhenMet,
    &[passed(Float).times(4), passed(Byte)],
);

static DISPLAY: ClassLayout = class(
    "Display",
    &[0, 1],
    WhenMet,
    &[passed(Byte).since(1), passed(Byte)],
);

static TURNOUT_WAY: ClassLayout = class(
    "Turnout way",
    &[0],
    WhenMet,
    &[passed(Pointer(&END)).times(2), passed(Integer)],
);

/// A plan that holds one is refused.
static CROSSING_WAY: ClassLayout = class("Crossing way", &[], WhenMet, &[]);

/// An arrow for the direction of travel on a way.
static DIRECTION_MARK: ClassLayout = class(
    "Direction mark",
    &[1],
    First,
    &[passed(Pointer(&STEP)), passed(Integer)],
);

/// The first version whose objects hold their members in place.
const IN_PLACE: u32 = 53;
/// The last version whose objects share their members.
const SHARING: u32 = 34;

/// A part from a library, in the coordinates of the plan.
pub(crate) static PART: ClassLayout = derived(
    &ELEMENT,
    "CPart",
    &[
        6, 8, 9, 10, 14, 15, 16, 18, 20, 21, 23, 24, 25, 31, 34, 53, 54, 56, 57, 58, 59, 61, 63,
        64, 65, 66, 68, 70, 71, 81, 82, 88, 93,
    ],
    &[
        kept(Name::Base, Object(&ELEMENT)).since(9),
        kept(Name::Article, Text).since(IN_PLACE),
        kept(Name::Library, Text).since(IN_PLACE),
        kept(Name::BuildStyle, Integer).since(IN_PLACE),
        kept(Name::Straights, List(&Object(&STRAIGHT))).since(IN_PLACE),
        kept(Name::Curves, List(&Object(&CURVE))).since(IN_PLACE),
        kept(Name::Bends, List(&Object(&BEND))).since(IN_PLACE),
        kept(Name::Gaps, List(&Object(&GAP))).since(IN_PLACE),
        kept(Name::Flex, Owned(&FLEX)).since(IN_PLACE),
        kept(Name::Ends, Set(&Owned(&END))).since(IN_PLACE),
        kept(Name::FlexEnds, Set(&Pointer(&END)))
            .since(IN_PLACE)
            .until(71),
        kept(Name::OtherEnds, Set(&Pointer(&END)))
            .since(IN_PLACE)
            .until(71),
        passed(Map(&[Pointer(&END), Pointer(&END)])).since(IN_PLACE),
        kept(Name::Steps, Set(&Owned(&STEP))).since(IN_PLACE),
        passed(List(&Object(&TURNOUT_WAY))).since(93),
        passed(List(&Object(&CROSSING_WAY))).since(93),
        passed(Text).since(93),
        kept(Name::Lines, List(&Object(&LINE))).since(IN_PLACE),
        kept(Name::Arcs, List(&Object(&ARC))).since(IN_PLACE),
        kept(Name::Polygons, List(&Object(&POLYGON))).since(IN_PLACE),
        kept(Name::Ellipses, List(&Object(&ELLIPSE))).since(IN_PLACE),
        kept(Name::Rectangles, List(&Object(&RECTANGLE))).since(IN_PLACE),
        passed(WideText).since(20).until(25),
        kept(Name::Article, WideText).since(20).until(SHARING),
        kept(Name::Library, WideText).since(20).until(SHARING),
        passed(Text).until(18),
        kept(Name::Article, Text).until(18),
        kept(Name::Library, Text).until(18),
        kept(Name::IsVisible, Byte).until(SHARING),
        kept(Name::Straights, List(&OldShared(&STRAIGHT))).until(SHARING),
        kept(Name::Curves, List(&OldShared(&CURVE))).until(SHARING),
        kept(Name::Bends, List(&OldShared(&BEND)))
            .since(10)
            .until(SHARING),
        kept(Name::Gaps, List(&OldShared(&GAP)))
            .since(14)
            .until(SHARING),
        kept(Name::Ends, Set(&OldShared(&END))).until(SHARING),
        kept(Name::FlexEnds, Set(&OldShared(&END))).until(SHARING),
        kept(Name::OtherEnds, Set(&OldShared(&END))).until(SHARING),
        kept(Name::Lines, List(&OldShared(&LINE)))
            .since(18)
            .until(SHARING),
        kept(Name::Arcs, List(&OldShared(&ARC)))
            .since(18)
            .until(SHARING),
        kept(Name::DrawnStraights, List(&OldShared(&STRAIGHT))).until(16),
        kept(Name::DrawnCurves, List(&OldShared(&CURVE))).until(16),
        kept(Name::Polygons, List(&OldShared(&POLYGON)))
            .since(8)
            .until(SHARING),
        kept(Name::Ellipses, List(&OldShared(&ELLIPSE)))
            .since(8)
            .until(SHARING),
        kept(Name::Rectangles, List(&OldShared(&RECTANGLE)))
            .since(8)
            .until(SHARING),
        passed(List(&OldShared(&POINT_WITH_HEIGHT))).until(10),
        passed(Object(&REDRAW_AREA)).until(9),
        passed(Integer).until(8),
        passed(Float).times(2).until(16),
        kept(Name::Flex, OldShared(&FLEX)).until(SHARING),
        kept(Name::Sections, OldShared(&SECTION_INFO)).until(8),
        passed(Map(&[OldShared(&END), OldShared(&END)])).until(SHARING),
        passed(Integer).until(16),
        kept(Name::Steps, Set(&OldShared(&STEP)))
            .since(14)
            .until(SHARING),
        passed(List(&Pair(&[OldShared(&END), OldShared(&END)]))).until(10),
        passed(List(&OldShared(&POINT_WITH_HEIGHT))).until(10),
        passed(Float).since(8).until(71),
        kept(Name::DirectionMarks, Set(&Shared(&DIRECTION_MARK))).since(IN_PLACE),
        passed(Byte).since(81),
        passed(Object(&DISPLAY)).since(56),
        kept(Name::DirectionMarks, Set(&OldShared(&DIRECTION_MARK)))
            .since(18)
            .until(SHARING),
    ],
);
