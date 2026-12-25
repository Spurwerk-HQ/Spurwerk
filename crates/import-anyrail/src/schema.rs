// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The classes of a plan and what each version of them stores, in the order of the file.

pub(crate) mod basics;
pub(crate) mod drawing;
pub(crate) mod figure;
pub(crate) mod object;
pub(crate) mod part;
pub(crate) mod plan;
mod properties;
mod settings;
pub(crate) mod track;

use std::cmp::Ordering;
use std::fmt;

/// The classes that a pointer names when it leads to them first.
pub(crate) static NAMED: [&ClassLayout; 14] = [
    &track::BUFFER_END,
    &track::GAP_END,
    &track::TRANSFER_TABLE_END,
    &track::TRACK_SEGMENT,
    &part::PART,
    &object::TEXT,
    &object::RULER,
    &drawing::MULTI_LINE,
    &drawing::SURFACE,
    &drawing::HEIGHT_CONTOUR,
    &drawing::TABLETOP,
    &object::GROUP,
    &object::PRODUCT,
    &object::WORK_AREA,
];

/// A field whose value is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Name {
    Alpha,
    Arcs,
    Article,
    /// The part of an object that belongs to the class it is derived from.
    Base,
    Bends,
    Blue,
    BuildStyle,
    Connections,
    ControlPoints,
    CornerRadius,
    CornerStyle,
    CornerStyles,
    Curves,
    Direction,
    DirectionMarks,
    DrawnCurves,
    DrawnStraights,
    Elements,
    Ellipses,
    End,
    EndPart,
    Ends,
    Fill,
    FillAlpha,
    FillBlue,
    FillGreen,
    FillRed,
    FirstControl,
    Flex,
    FlexEnds,
    FreeLines,
    From,
    Gaps,
    Gauge,
    Green,
    Group,
    Groups,
    Insulated,
    IsClosed,
    IsDashed,
    IsFilled,
    IsVisible,
    Layers,
    Library,
    LineColour,
    LineWidth,
    Lines,
    Locked,
    Maker,
    Names,
    Notes,
    /// The higher, the further in front.
    Order,
    OtherEnds,
    Parts,
    Picture,
    Plan,
    Points,
    Polygons,
    Position,
    Products,
    Radius,
    Rectangles,
    Red,
    Rotation,
    Route,
    Rulers,
    Scale,
    SecondControl,
    Sections,
    Segments,
    Start,
    StartPart,
    Steps,
    Straights,
    Sweep,
    Text,
    TextSize,
    Texts,
    To,
    Track,
    X,
    Y,
    Z,
}

/// What a field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Type {
    Byte,
    Integer,
    /// An integer that counts as a type of its own.
    Choice,
    Float,
    Text,
    WideText,
    /// So many bytes.
    Bytes(usize),
    /// An integer and as many bytes as it says.
    CountedBytes,
    /// An object in place.
    Object(&'static ClassLayout),
    Pointer(&'static ClassLayout),
    /// The three wrappers of a pointer, each a type of its own.
    Owned(&'static ClassLayout),
    Shared(&'static ClassLayout),
    OldShared(&'static ClassLayout),
    /// A wrapper of a [`Type::Inner`].
    Property(&'static Type),
    Inner(&'static Type),
    List(&'static Type),
    Set(&'static Type),
    /// A map holds [`Type::Entry`].
    Map(&'static [Type; 2]),
    /// A map that may hold a key several times.
    MultiMap(&'static [Type; 2]),
    /// A map whose keys and values follow each other without entries.
    PlainMap(&'static [Type; 2]),
    Entry(&'static [Type; 2]),
    Pair(&'static [Type; 2]),
}

impl Type {
    /// Whether an owned pointer is part of the type.
    pub(crate) fn has_owned(self) -> bool {
        match self {
            Self::Owned(_) => true,
            Self::Property(of) | Self::Inner(of) | Self::List(of) | Self::Set(of) => of.has_owned(),
            Self::Map(of)
            | Self::MultiMap(of)
            | Self::PlainMap(of)
            | Self::Entry(of)
            | Self::Pair(of) => of.iter().any(|of| of.has_owned()),
            Self::Byte
            | Self::Integer
            | Self::Choice
            | Self::Float
            | Self::Text
            | Self::WideText
            | Self::Bytes(_)
            | Self::CountedBytes
            | Self::Object(_)
            | Self::Pointer(_)
            | Self::Shared(_)
            | Self::OldShared(_) => false,
        }
    }
}

/// Whether a pointer to a class registers the class before it reads which class follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Registration {
    First,
    WhenMet,
}

/// A class with the fields of its versions. Its name tells it from the others.
pub(crate) struct ClassLayout {
    pub(crate) name: &'static str,
    /// The versions that are read.
    pub(crate) versions: &'static [u32],
    pub(crate) registration: Registration,
    /// The class that it is derived from.
    pub(crate) base: Option<&'static Self>,
    pub(crate) fields: &'static [Field],
}

impl ClassLayout {
    /// Whether a pointer to `other` may lead to this class.
    pub(crate) fn is_a(&self, other: &Self) -> bool {
        self == other || self.base.is_some_and(|base| base.is_a(other))
    }
}

impl fmt::Debug for ClassLayout {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name)
    }
}

impl PartialEq for ClassLayout {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for ClassLayout {}

impl PartialOrd for ClassLayout {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ClassLayout {
    fn cmp(&self, other: &Self) -> Ordering {
        self.name.cmp(other.name)
    }
}

/// Consecutive fields of one type in some versions of a class.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Field {
    /// `None` for fields that are only passed over.
    pub(crate) name: Option<Name>,
    pub(crate) kind: Type,
    pub(crate) count: usize,
    first: u32,
    last: u32,
}

impl Field {
    pub(crate) const fn is_in(&self, version: u32) -> bool {
        self.first <= version && version <= self.last
    }

    /// From this version on.
    const fn since(self, first: u32) -> Self {
        Self { first, ..self }
    }

    /// Up to this version.
    const fn until(self, last: u32) -> Self {
        Self { last, ..self }
    }

    const fn times(self, count: usize) -> Self {
        Self { count, ..self }
    }
}

const fn kept(name: Name, kind: Type) -> Field {
    Field {
        name: Some(name),
        ..passed(kind)
    }
}

const fn passed(kind: Type) -> Field {
    Field {
        name: None,
        kind,
        count: 1,
        first: 0,
        last: u32::MAX,
    }
}

const fn class(
    name: &'static str,
    versions: &'static [u32],
    registration: Registration,
    fields: &'static [Field],
) -> ClassLayout {
    ClassLayout {
        name,
        versions,
        registration,
        base: None,
        fields,
    }
}

const fn derived(
    base: &'static ClassLayout,
    name: &'static str,
    versions: &'static [u32],
    fields: &'static [Field],
) -> ClassLayout {
    ClassLayout {
        name,
        versions,
        registration: Registration::First,
        base: Some(base),
        fields,
    }
}
