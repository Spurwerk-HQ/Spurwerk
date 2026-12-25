// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings of a plan. Nothing of them is taken over.

use super::ClassLayout;
use super::Registration::First;
use super::Registration::WhenMet;
use super::Type;
use super::Type::Byte;
use super::Type::Choice;
use super::Type::Float;
use super::Type::Inner;
use super::Type::Integer;
use super::Type::List;
use super::Type::Object;
use super::Type::Owned;
use super::Type::PlainMap;
use super::Type::Property;
use super::Type::Shared;
use super::Type::Text;
use super::basics::COLOUR;
use super::basics::RATIO;
use super::class;
use super::passed;
use super::properties::PROPERTIES;

pub(super) const FLAG: Type = Property(&Inner(&Byte));
pub(super) const WHOLE: Type = Property(&Inner(&Integer));
pub(super) const CHOICE: Type = Property(&Inner(&Choice));
pub(super) const NUMBER: Type = Property(&Inner(&Float));

static SHADING: ClassLayout = class(
    "Shading",
    &[0, 1],
    WhenMet,
    &[
        passed(Integer).since(1),
        passed(Byte).until(0),
        passed(Object(&COLOUR)),
        passed(Text),
    ],
);

static CAMERA: ClassLayout = class(
    "Camera",
    &[0],
    WhenMet,
    &[passed(Byte), passed(List(&Float))],
);

pub(super) static VIEW_IN_SPACE: ClassLayout = class(
    "View in space",
    &[1],
    First,
    &[
        passed(Object(&SHADING)).times(6),
        passed(List(&Float)),
        passed(Float).times(2),
        passed(Object(&CAMERA)),
        passed(Byte),
        passed(Object(&CAMERA)),
        passed(Byte).times(5),
        passed(Integer),
    ],
);

static TEXT_STYLE: ClassLayout = class(
    "Text style",
    &[0, 1, 2],
    WhenMet,
    &[
        passed(Text),
        passed(Float),
        passed(Float).until(0),
        passed(Byte),
        passed(Byte).since(1),
        passed(Object(&COLOUR)).times(2).since(2),
    ],
);

pub(super) static USUAL_COLOURS: ClassLayout = class(
    "Usual colours",
    &[0, 1, 2, 4],
    WhenMet,
    &[
        passed(Property(&Inner(&Object(&COLOUR)))).until(1),
        passed(Property(&Inner(&Object(&COLOUR)))).times(2),
        passed(Property(&Inner(&Object(&COLOUR)))).until(1),
        passed(Property(&Inner(&Object(&COLOUR)))).times(4),
        passed(Property(&Inner(&Object(&COLOUR)))).times(2).since(4),
        passed(Property(&Inner(&Object(&COLOUR)))).since(1),
    ],
);

pub(super) static USUAL_TEXT_STYLES: ClassLayout = class(
    "Usual text styles",
    &[0, 1],
    WhenMet,
    &[
        passed(Property(&Inner(&Object(&TEXT_STYLE)))).times(5),
        passed(Property(&Inner(&Object(&TEXT_STYLE)))).since(1),
        passed(Property(&Inner(&Object(&TEXT_STYLE)))),
    ],
);

pub(super) static PRINT_SCALE: ClassLayout = class(
    "Print scale",
    &[0],
    WhenMet,
    &[
        passed(Integer),
        passed(Object(&RATIO)),
        passed(Float).times(2),
    ],
);

pub(super) static ARTICLE_SEARCH: ClassLayout = class(
    "Article search",
    &[0, 58],
    WhenMet,
    &[
        passed(Integer),
        passed(Text).times(3),
        passed(Integer).since(58),
    ],
);

static LIBRARY_SETTINGS: ClassLayout = class(
    "Library settings",
    &[0, 1],
    First,
    &[
        passed(Text),
        passed(WHOLE),
        passed(FLAG).times(2),
        passed(FLAG).since(1),
    ],
);

static LIBRARIES: ClassLayout = class(
    "Libraries",
    &[0],
    First,
    &[passed(PlainMap(&[Text, Owned(&LIBRARY_SETTINGS)]))],
);

pub(super) static SETTINGS: ClassLayout = class(
    "Settings",
    &[0],
    WhenMet,
    &[
        passed(Shared(&PROPERTIES)),
        passed(Shared(&LIBRARIES)),
        passed(Shared(&VIEW_IN_SPACE)),
    ],
);
