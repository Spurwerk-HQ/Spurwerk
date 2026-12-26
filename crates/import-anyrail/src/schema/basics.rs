// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Points, colours and texts that the other classes are made of.

use super::ClassLayout;
use super::Name;
use super::Registration::First;
use super::Registration::WhenMet;
use super::Type::Byte;
use super::Type::Float;
use super::Type::Integer;
use super::Type::Map;
use super::Type::Object;
use super::Type::OldShared;
use super::Type::Pair;
use super::Type::Shared;
use super::Type::Text;
use super::Type::WideText;
use super::class;
use super::kept;
use super::passed;

pub(crate) static POINT: ClassLayout = class(
    "Point",
    &[0],
    First,
    &[kept(Name::X, Float), kept(Name::Y, Float)],
);

pub(crate) static POINT_WITH_HEIGHT: ClassLayout = class(
    "Point with height",
    &[0],
    First,
    &[
        kept(Name::X, Float),
        kept(Name::Y, Float),
        kept(Name::Z, Float),
    ],
);

pub(crate) static RGB: ClassLayout = class(
    "Plain colour",
    &[0, 1],
    WhenMet,
    &[
        kept(Name::Red, Byte).since(1),
        kept(Name::Green, Byte).since(1),
        kept(Name::Blue, Byte).since(1),
        kept(Name::Red, Integer).until(0),
        kept(Name::Green, Integer).until(0),
        kept(Name::Blue, Integer).until(0),
    ],
);

pub(crate) static COLOUR: ClassLayout = class(
    "Colour",
    &[0, 1, 2],
    WhenMet,
    &[
        kept(Name::Base, Object(&RGB)).since(1),
        kept(Name::Alpha, Byte).since(2),
        kept(Name::Red, Integer).until(0),
        kept(Name::Green, Integer).until(0),
        kept(Name::Blue, Integer).until(0),
        kept(Name::Alpha, Integer).until(1),
    ],
);

pub(super) static RATIO: ClassLayout =
    class("Ratio", &[0], WhenMet, &[passed(Pair(&[Integer, Integer]))]);

/// What everything on a layer has.
pub(crate) static ELEMENT: ClassLayout = class(
    "Element",
    &[0, 1, 2, 3],
    WhenMet,
    &[
        passed(Integer),
        passed(Text).since(2),
        kept(Name::Order, Float).since(3),
        passed(WideText).since(1).until(1),
    ],
);

static LANGUAGE: ClassLayout = class(
    "Language",
    &[0, 1],
    WhenMet,
    &[
        kept(Name::Text, Text).since(1),
        kept(Name::Text, WideText).until(0),
    ],
);

static TRANSLATION: ClassLayout = class(
    "Translation",
    &[0, 1],
    First,
    &[
        passed(Object(&LANGUAGE)),
        kept(Name::Text, Text).since(1),
        kept(Name::Text, WideText).until(0),
        passed(Byte),
    ],
);

/// A text in several languages.
pub(super) static TRANSLATIONS: ClassLayout = class(
    "Translations",
    &[0, 1],
    WhenMet,
    &[
        kept(Name::Texts, Map(&[Object(&LANGUAGE), Shared(&TRANSLATION)])).since(1),
        kept(
            Name::Texts,
            Map(&[Object(&LANGUAGE), OldShared(&TRANSLATION)]),
        )
        .until(0),
    ],
);
