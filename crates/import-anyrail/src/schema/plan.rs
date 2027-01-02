// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The plan with its layers, connections and sections.

use super::ClassLayout;
use super::Name;
use super::Registration::First;
use super::Registration::WhenMet;
use super::Type::Byte;
use super::Type::Float;
use super::Type::Integer;
use super::Type::Map;
use super::Type::MultiMap;
use super::Type::Object;
use super::Type::OldShared;
use super::Type::Owned;
use super::Type::Pair;
use super::Type::Pointer;
use super::Type::Set;
use super::Type::Shared;
use super::Type::Text;
use super::Type::WideText;
use super::basics::COLOUR;
use super::basics::ELEMENT;
use super::basics::POINT_WITH_HEIGHT;
use super::basics::RGB;
use super::class;
use super::drawing::FREE_LINE;
use super::kept;
use super::object::GROUP;
use super::object::PRODUCT;
use super::object::RULER;
use super::object::TEXT;
use super::part::PART;
use super::passed;
use super::properties::OLD_PROPERTIES;
use super::settings::SETTINGS;
use super::track::CONNECTION;
use super::track::END;
use super::track::STEP;

static LAYER: ClassLayout = class(
    "Layer",
    &[0, 1, 2, 3],
    First,
    &[
        kept(Name::Text, Text).since(3),
        kept(Name::Text, WideText).since(1).until(2),
        kept(Name::Text, Text).until(0),
        kept(Name::IsVisible, Byte),
        kept(Name::Locked, Byte).since(2),
    ],
);

/// What stands on a layer.
static ELEMENTS: ClassLayout = class(
    "Elements",
    &[0, 1, 2, 3, 4],
    First,
    &[
        kept(Name::Elements, Set(&Shared(&ELEMENT))).since(4),
        kept(Name::Elements, Set(&OldShared(&ELEMENT)))
            .since(3)
            .until(3),
        kept(Name::Parts, Set(&OldShared(&PART))).until(2),
        kept(Name::FreeLines, Set(&OldShared(&FREE_LINE))).until(2),
        kept(Name::Texts, Set(&OldShared(&TEXT))).until(2),
        kept(Name::Rulers, Set(&OldShared(&RULER))).until(2),
        kept(Name::Groups, Set(&OldShared(&GROUP)))
            .since(1)
            .until(2),
        kept(Name::Products, Set(&OldShared(&PRODUCT)))
            .since(2)
            .until(2),
    ],
);

/// The colour and the name of an electrical section.
pub(super) static SECTION_INFO: ClassLayout = class(
    "Section description",
    &[0, 1, 2, 3, 5, 6],
    First,
    &[
        passed(Object(&RGB)).since(3),
        passed(Text).times(2).since(5),
        passed(Text).since(5).until(5),
        passed(Object(&COLOUR)).since(1).until(2),
        passed(Integer).times(3).until(0),
        passed(Integer).until(3),
        passed(WideText).times(2).since(2).until(3),
        passed(Float).since(2).until(5),
        passed(Text).until(1),
    ],
);

static SECTION: ClassLayout = class(
    "Section",
    &[1],
    First,
    &[passed(Shared(&SECTION_INFO)), passed(Set(&Pointer(&STEP)))],
);

static WAY_OF_PART: ClassLayout = class(
    "Way of a part",
    &[0],
    WhenMet,
    &[passed(OldShared(&PART)), passed(OldShared(&STEP))],
);

static SECTIONS: ClassLayout = class(
    "Sections",
    &[0, 1, 2, 3],
    WhenMet,
    &[
        kept(Name::Sections, Set(&Shared(&SECTION))).since(3),
        kept(Name::Sections, Set(&OldShared(&SECTION)))
            .since(2)
            .until(2),
        kept(
            Name::Sections,
            Map(&[Object(&WAY_OF_PART), OldShared(&SECTION_INFO)]),
        )
        .until(1),
    ],
);

static CONNECTIONS: ClassLayout = class(
    "Connections",
    &[0, 2],
    WhenMet,
    &[
        kept(Name::Connections, Set(&Shared(&CONNECTION))).since(2),
        kept(Name::Connections, Set(&OldShared(&CONNECTION))).until(0),
        passed(Set(&OldShared(&END))).until(0),
        passed(Map(&[OldShared(&END), OldShared(&CONNECTION)])).until(0),
    ],
);

/// Which element belongs to which.
static LINKS: ClassLayout = class(
    "Links",
    &[0],
    WhenMet,
    &[
        passed(Shared(&ELEMENT)),
        passed(Map(&[Pointer(&ELEMENT), Set(&Pointer(&ELEMENT))])),
        passed(Map(&[Pointer(&ELEMENT), Pointer(&ELEMENT)])),
        passed(Map(&[
            Pair(&[Pointer(&ELEMENT), Pointer(&ELEMENT)]),
            Integer,
        ])),
    ],
);

static NOTES: ClassLayout = class(
    "Notes",
    &[0],
    First,
    &[kept(Name::Text, Text), passed(Integer)],
);

static USUAL_TEXT: ClassLayout = class("Usual text", &[0], WhenMet, &[passed(Text), passed(Float)]);

pub(crate) static PLAN: ClassLayout = class(
    "Plan",
    &[10, 11, 12, 18, 19, 20, 30, 31],
    First,
    &[
        passed(Integer).times(3),
        passed(Object(&SETTINGS)).since(20),
        passed(Object(&OLD_PROPERTIES)).until(19),
        kept(Name::Layers, Map(&[Shared(&LAYER), Shared(&ELEMENTS)])).since(19),
        passed(Shared(&LAYER)).since(19),
        kept(Name::Base, Object(&SECTIONS)).since(12),
        kept(Name::Base, Object(&CONNECTIONS)).since(18),
        passed(Object(&LINKS)).since(30),
        kept(Name::Notes, Shared(&NOTES)).since(30),
        passed(Set(&Pointer(&ELEMENT))).since(19).until(20),
        kept(
            Name::Sections,
            Map(&[OldShared(&PART), OldShared(&SECTION_INFO)]),
        )
        .since(11)
        .until(11),
        kept(Name::Parts, Set(&OldShared(&PART))).until(10),
        kept(Name::Connections, Set(&OldShared(&CONNECTION))).until(12),
        passed(Map(&[OldShared(&END), OldShared(&PART)]))
            .times(2)
            .until(10),
        passed(Set(&OldShared(&END))).until(10),
        passed(Map(&[OldShared(&POINT_WITH_HEIGHT), OldShared(&PART)]))
            .times(2)
            .until(10),
        kept(
            Name::FreeLines,
            Map(&[Pair(&[Float, Integer]), OldShared(&FREE_LINE)]),
        )
        .until(10),
        passed(Integer).until(10),
        passed(Integer).since(11),
        passed(Object(&USUAL_TEXT)).since(31),
        kept(
            Name::Layers,
            Map(&[OldShared(&LAYER), OldShared(&ELEMENTS)]),
        )
        .since(11)
        .until(18),
        passed(OldShared(&LAYER)).since(11).until(18),
        passed(Object(&ELEMENTS)).since(18).until(18),
        passed(Set(&OldShared(&ELEMENT))).since(11).until(12),
        passed(Map(&[OldShared(&POINT_WITH_HEIGHT), OldShared(&FREE_LINE)])).until(10),
        kept(Name::Texts, Set(&OldShared(&TEXT))).until(10),
        passed(Set(&Integer)).until(10),
        kept(Name::Rulers, MultiMap(&[Float, OldShared(&RULER)])).until(10),
        passed(Map(&[OldShared(&POINT_WITH_HEIGHT), OldShared(&RULER)])).until(10),
        passed(Integer).until(10),
    ],
);

/// The one object of a file.
pub(crate) static FILE: ClassLayout = class(
    "File",
    &[0, 1],
    WhenMet,
    &[
        kept(Name::Plan, Owned(&PLAN)).since(1),
        kept(Name::Plan, OldShared(&PLAN)).until(0),
    ],
);
