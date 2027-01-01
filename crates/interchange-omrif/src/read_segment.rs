// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a curve of a way without a copy of what the file says about it.

use serde::Deserialize;
use serde::Deserializer;
use serde::de::Error;

use crate::file::Coordinates;
use crate::file::Segment;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Line,
    Gap,
    Arc,
    Bezier,
}

/// What a curve of any kind may say.
#[derive(Debug, Deserialize)]
struct Members {
    #[serde(rename = "type")]
    kind: Kind,
    p1: Option<Coordinates>,
    p2: Option<Coordinates>,
    center: Option<[f64; 2]>,
    radius: Option<f64>,
    direction: Option<f64>,
    angle: Option<f64>,
    cp1: Option<Coordinates>,
    cp2: Option<[f64; 2]>,
    cp3: Option<[f64; 2]>,
    cp4: Option<Coordinates>,
}

impl<'de> Deserialize<'de> for Segment {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let members = Members::deserialize(deserializer)?;
        let p1 = needed(members.p1, "p1");
        let p2 = needed(members.p2, "p2");
        Ok(match members.kind {
            Kind::Line => Self::Line { p1: p1?, p2: p2? },
            Kind::Gap => Self::Gap { p1: p1?, p2: p2? },
            Kind::Arc => Self::Arc {
                p1: p1?,
                p2: p2?,
                center: needed(members.center, "center")?,
                radius: members.radius.unwrap_or_default(),
                direction: needed(members.direction, "direction")?,
                angle: members.angle.unwrap_or_default(),
            },
            Kind::Bezier => Self::Bezier {
                cp1: needed(members.cp1, "cp1")?,
                cp2: needed(members.cp2, "cp2")?,
                cp3: needed(members.cp3, "cp3")?,
                cp4: needed(members.cp4, "cp4")?,
            },
        })
    }
}

fn needed<T, E: Error>(member: Option<T>, name: &'static str) -> Result<T, E> {
    member.ok_or_else(|| E::missing_field(name))
}

#[cfg(test)]
mod tests {
    use serde_json::Value;
    use serde_json::json;

    use super::*;

    #[test]
    fn a_curve_needs_the_members_of_its_kind() {
        let line = json!({ "type": "line", "p1": [0, 0], "p2": [1, 0, 2] });
        let gap = json!({ "type": "gap", "p1": [0, 0], "p2": [1, 0] });
        let arc = json!({
            "type": "arc", "p1": [0, 0], "p2": [1, 1], "center": [0, 1], "direction": 90,
        });
        let bezier = json!({
            "type": "bezier", "cp1": [0, 0], "cp2": [1, 0], "cp3": [2, 1], "cp4": [3, 1],
        });
        let is_read = |curve: &Value| serde_json::from_value::<Segment>(curve.clone()).is_ok();
        for curve in [line, gap, arc, bezier] {
            assert!(is_read(&curve), "{curve}");
            for name in curve.as_object().unwrap().keys() {
                let mut without = curve.clone();
                without.as_object_mut().unwrap().remove(name);
                assert!(!is_read(&without), "{without}");
            }
        }
    }
}
