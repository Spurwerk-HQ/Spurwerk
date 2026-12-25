// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts of a file that Spurwerk uses, by their names in the schema.

use serde::Deserialize;
use serde::Serialize;

/// A whole file.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct File {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) version: Option<String>,
    pub(crate) layout: Layout,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Layout {
    pub(crate) attributes: LayoutAttributes,
    pub(crate) connections: Vec<[u64; 2]>,
    pub(crate) endpoints: Vec<Endpoint>,
    pub(crate) parts: Vec<Part>,
    pub(crate) sections: Vec<Section>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct LayoutAttributes {
    pub(crate) units: Units,
    /// The size from left to right.
    pub(crate) length: f64,
    /// The size from top to bottom.
    pub(crate) width: f64,
}

/// The unit of every length of a file.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Units {
    Mm,
    Cm,
    M,
    Inch,
    Foot,
}

impl Units {
    pub(crate) const fn millimetres(self) -> f64 {
        match self {
            Self::Mm => 1.0,
            Self::Cm => 10.0,
            Self::M => 1000.0,
            Self::Inch => 25.4,
            Self::Foot => 304.8,
        }
    }
}

/// `x`, `y` and, where the height is known, `z`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum Coordinates {
    Flat([f64; 2]),
    Raised([f64; 3]),
}

impl Coordinates {
    pub(crate) const fn flat(self) -> [f64; 2] {
        match self {
            Self::Flat(place) => place,
            Self::Raised([x, y, _]) => [x, y],
        }
    }

    pub(crate) const fn height(self) -> Option<f64> {
        match self {
            Self::Flat(_) => None,
            Self::Raised([_, _, z]) => Some(z),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Endpoint {
    pub(crate) id: u64,
    pub(crate) coord: Coordinates,
    pub(crate) direction: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct Part {
    pub(crate) attributes: PartAttributes,
    pub(crate) endpoint_ids: Vec<u64>,
    pub(crate) routes: Vec<Route>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) switchpoints: Vec<Switchpoint>,
    #[serde(skip_deserializing, skip_serializing_if = "Vec::is_empty")]
    pub(crate) crossingpoints: Vec<Crossingpoint>,
    /// What a program shows of the part.
    #[serde(skip_deserializing)]
    pub(crate) drawing: Option<Drawing>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PartAttributes {
    #[serde(default)]
    pub(crate) id: u64,
    #[serde(default, rename = "type")]
    pub(crate) kind: PartKind,
    pub(crate) bridge: bool,
    pub(crate) hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) label: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum PartKind {
    Straight,
    Curve,
    Flex,
    #[serde(rename = "turnout-left")]
    TurnoutLeft,
    #[serde(rename = "turnout-right")]
    TurnoutRight,
    Turnout,
    ThreeWay,
    FourWay,
    Crossing,
    SlipSwitch,
    Crossover,
    Buffer,
    Turntable,
    TransferTable,
    #[default]
    #[serde(other)]
    Unknown,
}

/// A way through a part.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct Route {
    pub(crate) from: u64,
    pub(crate) to: u64,
    pub(crate) direction_of_travel: Travel,
    #[serde(default)]
    pub(crate) length: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) section: Option<u64>,
    #[serde(default, rename = "route", skip_serializing_if = "Vec::is_empty")]
    pub(crate) segments: Vec<Segment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Travel {
    Forth,
    Back,
    Both,
}

/// A curve of a way, from its first point to its last.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(crate) enum Segment {
    Line {
        p1: Coordinates,
        p2: Coordinates,
    },
    Gap {
        p1: Coordinates,
        p2: Coordinates,
    },
    Arc {
        p1: Coordinates,
        p2: Coordinates,
        center: [f64; 2],
        #[serde(default)]
        radius: f64,
        /// The direction in which the way leaves the first point.
        direction: f64,
        /// The turn, counter-clockwise when written. Files differ in its sign.
        #[serde(default)]
        angle: f64,
    },
    Bezier {
        cp1: Coordinates,
        cp2: [f64; 2],
        cp3: [f64; 2],
        cp4: Coordinates,
    },
}

/// The leg that a part with moving points opens between two of its endpoints.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Switchpoint {
    pub(crate) from: u64,
    pub(crate) to: u64,
    pub(crate) leg: Leg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Leg {
    N,
    LL,
    L,
    R,
    RR,
}

impl Leg {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::N => "N",
            Self::LL => "LL",
            Self::L => "L",
            Self::R => "R",
            Self::RR => "RR",
        }
    }
}

/// The curves of a part as strokes.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Drawing {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) lines: Vec<Stroke>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) arcs: Vec<Stroke>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) beziers: Vec<Stroke>,
}

/// A stroke. The example of the format is drawn as wide as its gauge.
#[derive(Debug, Serialize)]
pub(crate) struct Stroke {
    #[serde(flatten)]
    pub(crate) curve: Segment,
    pub(crate) width: f64,
}

/// Two ways of a part that cross.
#[derive(Debug, Serialize)]
pub(crate) struct Crossingpoint {
    pub(crate) from1: u64,
    pub(crate) to1: u64,
    pub(crate) from2: u64,
    pub(crate) to2: u64,
}

/// Track that is insulated from the rest.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Section {
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) length: f64,
}
