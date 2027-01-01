// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a file may hold at most.

use serde_json::Value;
use serde_json::json;

use super::*;

/// A curve of a piece of the sample file.
const CURVE: &str = "/pieces/6/geometry/positions/0/ways/0/0";

/// The sample file with `value` at `pointer` in its entry of this index.
fn with_value(entry: usize, pointer: &str, value: &Value) -> Vec<u8> {
    changed(|entries| {
        let content = &mut entries[entry].1;
        let mut json: Value = serde_json::from_slice(&frame::decompress(content).unwrap()).unwrap();
        *json.pointer_mut(pointer).unwrap() = value.clone();
        *content = frame::compress(json.to_string().as_bytes()).unwrap();
    })
}

/// The parts of `file` that are reported as damaged.
fn damaged(file: &[u8]) -> Vec<PartReport> {
    match read(file).unwrap().access {
        Access::Editable => Vec::new(),
        Access::ReadOnly(reports) => reports,
    }
}

#[test]
fn values_have_a_range() {
    let straight = |length: f64| {
        let start = json!({ "at": [0, 0], "direction": 0 });
        json!({ "kind": "sweep", "start": start, "length": length, "curvature": [0, 0] })
    };
    let place = "/pieces/0/placement/at/0";
    let gauge = "/articles/0/gauge";
    for (entry, part, pointer, within, beyond) in [
        (1, PROJECT, "/gauge", json!(1435), json!(2001)),
        (1, PROJECT, "/minimumRadius", json!(1e7), json!(1.1e7)),
        (2, ARTICLES, gauge, json!(45), json!(1e-9)),
        (3, TRACK, place, json!(-1e7), json!(1e160)),
        (3, TRACK, CURVE, straight(9.9e6), straight(1.1e7)),
    ] {
        let read_part = |value| damaged(&with_value(entry, pointer, value));
        assert_eq!(read_part(&within), [], "{pointer} {within}");
        let problem = PartProblem::Damaged;
        let report = PartReport { part, problem };
        assert_eq!(read_part(&beyond), [report], "{pointer} {beyond}");
    }
}

#[test]
fn a_bezier_without_a_finite_length_is_damage() {
    for points in [
        json!([[0, 0], [1e308, 1e308], [-1e308, 1e308], [0, 0]]),
        json!([[1.1e308, -5e307], [8e307, 0], [0, 377_000], [9e199, 0]]),
        json!([[0, 0], [1e160, 3e160], [-2e160, 1e160], [1e160, 0]]),
    ] {
        let curve = json!({ "kind": "bezier", "points": points });
        let file = with_value(3, CURVE, &curve);
        assert_eq!(damaged(&file).len(), 1, "{points}");
    }
}
