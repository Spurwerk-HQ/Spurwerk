// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Invented measures of every kind that fixes its geometry.

use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::measures::Measures;
use crate::measures::SlipKind;
use crate::value::Value;

pub(crate) fn mm(value: f64) -> Value<Length> {
    Value::plain(Length::from_millimetres(value))
}

pub(crate) fn degrees(value: f64) -> Value<Angle> {
    Value::plain(Angle::from_degrees(value))
}

pub(crate) fn turnout(side: Side) -> Measures {
    Measures::Turnout {
        length: mm(200.0),
        lead: mm(10.0),
        radius: mm(500.0),
        angle: degrees(20.0),
        side,
    }
}

pub(crate) fn curved_turnout() -> Measures {
    Measures::CurvedTurnout {
        inner_radius: mm(360.0),
        inner_angle: degrees(30.0),
        lead: mm(60.0),
        outer_radius: mm(360.0),
        outer_angle: degrees(30.0),
        side: Side::Left,
    }
}

pub(crate) fn crossing(side: Side) -> Measures {
    Measures::Crossing {
        length: mm(200.0),
        crossing_length: mm(180.0),
        angle: degrees(15.0),
        side,
    }
}

pub(crate) fn slip(kind: SlipKind) -> Measures {
    Measures::Slip {
        kind,
        length: mm(200.0),
        angle: degrees(15.0),
        radius: mm(500.0),
    }
}

pub(crate) fn turntable() -> Measures {
    Measures::Turntable {
        diameter: mm(300.0),
        division: degrees(7.5),
    }
}

pub(crate) fn transfer_table() -> Measures {
    Measures::TransferTable {
        length: mm(300.0),
        spacing: mm(60.0),
        tracks: Value::plain(4),
    }
}

/// One of every kind.
pub(crate) fn all() -> Vec<Measures> {
    vec![
        Measures::Straight { length: mm(200.0) },
        Measures::Curve {
            radius: mm(360.0),
            angle: degrees(30.0),
        },
        turnout(Side::Left),
        turnout(Side::Right),
        curved_turnout(),
        crossing(Side::Left),
        crossing(Side::Right),
        slip(SlipKind::Single),
        slip(SlipKind::Double),
        turntable(),
        transfer_table(),
        Measures::Flex { length: mm(900.0) },
    ]
}
