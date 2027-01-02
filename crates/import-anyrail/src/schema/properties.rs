// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The properties of a plan: units, limits, grids and how it is shown. Nothing of them is taken
//! over.

use super::ClassLayout;
use super::Registration::First;
use super::Registration::WhenMet;
use super::Type::Byte;
use super::Type::Float;
use super::Type::Integer;
use super::Type::Object;
use super::Type::Pair;
use super::basics::RATIO;
use super::class;
use super::passed;
use super::settings::ARTICLE_SEARCH;
use super::settings::CHOICE;
use super::settings::FLAG;
use super::settings::NUMBER;
use super::settings::PRINT_SCALE;
use super::settings::USUAL_COLOURS;
use super::settings::USUAL_TEXT_STYLES;
use super::settings::VIEW_IN_SPACE;
use super::settings::WHOLE;

/// The first version whose values have wrappers.
const WRAPPED: u32 = 27;
/// The last version whose values stand alone.
const PLAIN: u32 = 24;

/// The properties up to plan version 19.
pub(super) static OLD_PROPERTIES: ClassLayout = class(
    "Old properties",
    &[9, 12, 13, 17, 19, 23, 24, 27, 28, 29, 30, 31, 33, 34, 36],
    WhenMet,
    &[
        passed(NUMBER).times(5).since(WRAPPED),
        passed(NUMBER).since(34),
        passed(FLAG).since(WRAPPED),
        passed(Float).times(3).until(PLAIN),
        passed(Float).times(2).since(17).until(PLAIN),
        passed(Integer).until(13),
        passed(Byte).until(PLAIN),
        passed(Object(&RATIO)).since(23),
        passed(Object(&PRINT_SCALE)).since(33),
        passed(Object(&RATIO)).since(19).until(19),
        passed(Integer).until(17),
        passed(Float).since(23).until(31),
        passed(NUMBER).since(WRAPPED),
        passed(FLAG).since(WRAPPED),
        passed(FLAG).since(28),
        passed(NUMBER).times(5).since(WRAPPED),
        passed(Float).until(PLAIN),
        passed(Byte).until(PLAIN),
        passed(Float).times(5).until(PLAIN),
        passed(Integer).since(17),
        passed(Byte).times(2),
        passed(Float).since(24),
        passed(Byte).times(6),
        passed(Byte).times(2).since(12),
        passed(Byte).since(29),
        passed(Byte).since(33),
        passed(FLAG).since(WRAPPED),
        passed(Byte).since(12).until(PLAIN),
        passed(Byte).times(2).since(17).until(PLAIN),
        passed(Byte).times(2).since(19),
        passed(Byte).since(23),
        passed(Byte).since(24),
        passed(Integer).until(PLAIN),
        passed(Byte).times(2),
        passed(CHOICE).since(WRAPPED),
        passed(WHOLE).since(WRAPPED),
        passed(WHOLE).since(33),
        passed(FLAG).times(2).since(WRAPPED),
        passed(NUMBER).since(WRAPPED),
        passed(Float).until(PLAIN),
        passed(Integer).since(13),
        passed(FLAG).since(WRAPPED),
        passed(NUMBER).since(WRAPPED),
        passed(Object(&USUAL_COLOURS)).since(WRAPPED),
        passed(Object(&USUAL_TEXT_STYLES)).since(36),
        passed(Byte).since(WRAPPED),
        passed(Byte).since(34),
        passed(Object(&VIEW_IN_SPACE)).since(30),
        passed(Byte).times(3).since(31),
        passed(Byte).since(36),
        passed(Object(&ARTICLE_SEARCH)).since(36),
        passed(Byte).since(17).until(PLAIN),
        passed(Float).since(17).until(PLAIN),
    ],
);

/// The properties from plan version 20 on.
pub(super) static PROPERTIES: ClassLayout = class(
    "Properties",
    &[0, 1, 2, 4, 5, 6, 9],
    First,
    &[
        passed(NUMBER).times(2),
        passed(FLAG).since(9),
        passed(NUMBER).times(2).since(9),
        passed(Byte).since(9),
        passed(NUMBER).times(4),
        passed(FLAG).times(2),
        passed(CHOICE),
        passed(WHOLE).times(2),
        passed(NUMBER),
        passed(FLAG).times(2),
        passed(NUMBER),
        passed(FLAG),
        passed(NUMBER).times(5),
        passed(Integer),
        passed(Byte).times(2),
        passed(Float),
        passed(Byte).times(14),
        passed(Byte).times(7).since(4),
        passed(Byte).times(6),
        passed(Byte).since(5),
        passed(Byte).times(4),
        passed(FLAG).times(2),
        passed(FLAG).since(9),
        passed(NUMBER).times(3),
        passed(Integer),
        passed(Object(&RATIO)),
        passed(Pair(&[Float, Float])).since(2),
        passed(Object(&USUAL_COLOURS)),
        passed(Object(&USUAL_TEXT_STYLES)),
        passed(Object(&PRINT_SCALE)),
        passed(Byte),
        passed(Object(&ARTICLE_SEARCH)),
        passed(Byte).times(2).since(1),
        passed(Byte).since(6),
    ],
);
