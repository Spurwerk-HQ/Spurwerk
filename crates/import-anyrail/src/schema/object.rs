// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Texts, rulers, groups and products on a layer.

use super::ClassLayout;
use super::Name;
use super::Registration::WhenMet;
use super::Type::Bytes;
use super::Type::Float;
use super::Type::Integer;
use super::Type::List;
use super::Type::Object;
use super::Type::OldShared;
use super::Type::Owned;
use super::Type::Set;
use super::Type::Shared;
use super::Type::Text;
use super::Type::WideText;
use super::basics::COLOUR;
use super::basics::ELEMENT;
use super::basics::POINT;
use super::basics::POINT_WITH_HEIGHT;
use super::basics::RGB;
use super::basics::TRANSLATIONS;
use super::class;
use super::derived;
use super::drawing::FREE_LINE;
use super::kept;
use super::passed;

/// Lines of text from a point in a direction.
pub(crate) static TEXT: ClassLayout = derived(
    &ELEMENT,
    "CText",
    &[2, 4, 5, 6, 8, 10, 11, 12, 13],
    &[
        kept(Name::Base, Object(&ELEMENT)).since(4),
        passed(Integer).since(10).until(12),
        kept(Name::LineColour, Object(&RGB)).since(10),
        kept(Name::LineColour, Object(&COLOUR)).since(8).until(8),
        kept(Name::Red, Integer).until(6),
        kept(Name::Green, Integer).until(6),
        kept(Name::Blue, Integer).until(6),
        kept(Name::X, Float),
        kept(Name::Y, Float),
        kept(Name::Order, Float).until(11),
        passed(Text).since(11),
        passed(WideText).since(8).until(10),
        passed(Text).since(4).until(6),
        kept(Name::TextSize, Float).since(6),
        kept(Name::Texts, List(&Text)).since(11),
        kept(Name::Texts, List(&WideText)).since(8).until(10),
        kept(Name::TextSize, Integer).until(5),
        kept(Name::Texts, List(&Text)).since(5).until(6),
        kept(Name::Text, Text).until(4),
        kept(Name::Direction, Float),
    ],
);

pub(crate) static RULER: ClassLayout = derived(
    &ELEMENT,
    "CRuler",
    &[0, 1, 2, 4, 5, 7, 8, 10],
    &[
        kept(Name::Base, Object(&ELEMENT)).since(1),
        passed(Integer).since(5).until(8),
        kept(Name::Start, Owned(&POINT)).since(7),
        kept(Name::End, Owned(&POINT)).since(7),
        kept(Name::LineColour, Object(&RGB)).since(8),
        kept(Name::LineWidth, Float).since(8),
        kept(Name::Start, OldShared(&POINT)).since(2).until(5),
        kept(Name::End, OldShared(&POINT)).since(2).until(5),
        kept(Name::Start, OldShared(&POINT_WITH_HEIGHT)).until(1),
        kept(Name::End, OldShared(&POINT_WITH_HEIGHT)).until(1),
        kept(Name::Red, Integer).until(7),
        kept(Name::Green, Integer).until(7),
        kept(Name::Blue, Integer).until(7),
        passed(Integer),
        passed(Float),
        kept(Name::Order, Float).until(8),
        passed(Text).since(7),
        passed(WideText).since(4).until(5),
        passed(Float).since(4),
        passed(Text).since(7),
        passed(WideText).since(4).until(5),
        passed(Float).since(4),
    ],
);

static GROUP_NOTE: ClassLayout = class("Group note", &[0], WhenMet, &[passed(WideText)]);

static SHORT_GROUP_NOTE: ClassLayout = class("Short group note", &[0], WhenMet, &[passed(Text)]);

pub(crate) static GROUP: ClassLayout = derived(
    &ELEMENT,
    "CGroup",
    &[0, 1, 2, 3, 6, 7, 8],
    &[
        kept(Name::Base, Object(&ELEMENT)),
        passed(Integer).since(3),
        kept(Name::Text, Text).since(7),
        passed(Text).since(7),
        kept(Name::Text, WideText).since(2).until(6),
        passed(WideText).since(6).until(6),
        passed(Object(&GROUP_NOTE)).since(2).until(3),
        passed(Object(&SHORT_GROUP_NOTE)).until(1),
        kept(Name::Text, Text).until(1),
        kept(Name::Elements, Set(&Shared(&ELEMENT))).since(7),
        kept(Name::Elements, Set(&OldShared(&ELEMENT)))
            .since(6)
            .until(6),
        passed(Bytes(8)).since(6).until(7),
        kept(Name::FreeLines, Set(&OldShared(&FREE_LINE))).until(3),
        kept(Name::Texts, Set(&OldShared(&TEXT))).until(3),
        kept(Name::Groups, Set(&OldShared(&GROUP)))
            .since(1)
            .until(3),
    ],
);

/// What a product is. The fields for its designer are only passed over.
static PRODUCT_DESCRIPTION: ClassLayout = class(
    "Product description",
    &[2, 3],
    WhenMet,
    &[
        passed(Text).since(3),
        passed(WideText).until(2),
        passed(Integer),
        kept(Name::Names, Object(&TRANSLATIONS)),
        kept(Name::Maker, Text).since(3),
        kept(Name::Article, Text).since(3),
        kept(Name::Maker, WideText).until(2),
        kept(Name::Article, WideText).until(2),
        passed(Object(&TRANSLATIONS)).times(2),
        passed(Text).times(3).since(3),
        passed(WideText).times(3).until(2),
    ],
);

/// A drawing of a product with its maker and article number.
pub(crate) static PRODUCT: ClassLayout = derived(
    &ELEMENT,
    "CUdo",
    &[1, 3, 4],
    &[
        kept(Name::Base, Object(&ELEMENT)),
        passed(Text).since(3),
        kept(Name::Group, Shared(&GROUP)).since(3),
        passed(WideText).until(1),
        kept(Name::Group, OldShared(&GROUP)).until(1),
        kept(Name::Base, Object(&PRODUCT_DESCRIPTION)),
    ],
);

pub(crate) static WORK_AREA: ClassLayout = derived(
    &ELEMENT,
    "CWorkArea",
    &[0],
    &[kept(Name::Base, Object(&ELEMENT))],
);
