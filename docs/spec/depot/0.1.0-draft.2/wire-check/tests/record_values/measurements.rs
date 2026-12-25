// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Validate recorded opening sections before applying curve allowances.

use serde_json::{Value, json};

use super::{exact, review};

#[derive(Clone, Copy, PartialEq, PartialOrd)]
struct Micrometres(u64);

fn offset(value: &Value) -> Option<Micrometres> {
    exact::thousandths(value.as_str()?).map(Micrometres)
}

fn valid_sections(sections: &[Value]) -> bool {
    let mut previous = None;
    for section in sections {
        let (Some(height), Some(left), Some(right), Some(width)) = (
            offset(&section["aboveRailMm"]),
            offset(&section["leftMm"]),
            offset(&section["rightMm"]),
            offset(&section["widthMm"]),
        ) else {
            return false;
        };
        if previous.is_some_and(|last| height <= last) || left.0 + right.0 != width.0 {
            return false;
        }
        previous = Some(height);
    }
    true
}

pub(super) fn valid(dimensions: &Value) -> bool {
    dimensions.is_null()
        || dimensions["openings"].as_array().is_some_and(|openings| {
            openings.iter().all(|opening| {
                opening["sections"]
                    .as_array()
                    .is_some_and(|rows| valid_sections(rows))
            })
        })
}

fn check(fields: &Value, expected: bool) {
    for body in review::messages(fields) {
        assert_eq!(review::accepts(&body, &[]), expected);
    }
}

#[test]
fn separate_openings_restart_at_rail_level_on_every_message_path() {
    let mut locomotive: Value =
        serde_json::from_str(include_str!("../../../examples/record.json")).expect("locomotive");
    let fields = &mut locomotive["item"]["fields"];
    let rows = json!([
        {"aboveRailMm":"0","leftMm":"0.1","rightMm":"0.20","widthMm":"0.300"},
        {"aboveRailMm":"9.999","leftMm":"20.001","rightMm":"20","widthMm":"40.001"},
        {"aboveRailMm":"10","leftMm":"999999999.998","rightMm":"0.001","widthMm":"999999999.999"}
    ]);
    for opening in fields["dimensions"]["openings"]
        .as_array_mut()
        .expect("profiles")
    {
        opening["sections"] = rows.clone();
    }
    check(fields, true);
    for (name, value) in [
        ("widthMm", "999999999.998"),
        ("leftMm", "999999999.999"),
        ("rightMm", "0"),
        ("aboveRailMm", "9.999"),
        ("aboveRailMm", "9.998"),
    ] {
        let path = "/dimensions/openings/3/sections/2";
        let saved = fields.pointer_mut(path).expect("last section")[name].take();
        fields.pointer_mut(path).expect("last section")[name] = json!(value);
        check(fields, false);
        fields.pointer_mut(path).expect("last section")[name] = saved;
    }
    fields["dimensions"]["openings"][0]["sections"][1]["aboveRailMm"] = json!("0.00");
    check(fields, false);
}
