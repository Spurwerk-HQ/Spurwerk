// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a file may hold at most.

use serde_json::Value;
use serde_json::json;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingPath;
use spwk_track::api::Label;
use spwk_track::api::TrackPlan;

use super::*;
use crate::attachments::AttachmentValue;
use crate::parts::ARTICLES;

/// The sample file with `value` at `pointer` in its entry of this index.
fn with_value(entry: usize, pointer: &str, value: &Value) -> Vec<u8> {
    changed(|entries| {
        let content = &mut entries[entry].1;
        let mut json: Value = serde_json::from_slice(&decompress(content).unwrap()).unwrap();
        *json.pointer_mut(pointer).unwrap() = value.clone();
        *content = compress(json.to_string().as_bytes()).unwrap();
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
        let start = json!({ "atMm": [0, 0], "directionDeg": 0 });
        json!({ "kind": "sweep", "start": start, "lengthMm": length, "curvaturePerMm": [0, 0] })
    };
    let line = |end: f64| json!({ "kind": "line", "endsMm": [[0, 0], [end, 0]] });
    let path = |length: f64| json!({ "kind": "path", "curves": [straight(length)] });
    let place = "/pieces/0/placement/atMm/0";
    let gauge = "/articles/0/article/track/gaugeMm";
    for (entry, part, pointer, within, beyond) in [
        (1, PROJECT, "/gaugeMm", json!(1435), json!(2001)),
        (1, PROJECT, "/gridSpacingMm", json!(1), json!(1e-9)),
        (1, PROJECT, "/minimumRadiusMm", json!(1e7), json!(1.1e7)),
        (2, ARTICLES, gauge, json!(45), json!(1e-9)),
        (3, TRACK, place, json!(-1e7), json!(1e160)),
        (3, TRACK, "/drawings/0/shape", line(1e7), line(1.1e7)),
        (3, TRACK, "/drawings/0/shape", path(9.9e6), path(1.1e7)),
    ] {
        let read_part = |value| damaged(&with_value(entry, pointer, value));
        assert_eq!(read_part(&within), [], "{pointer} {within}");
        let problem = PartProblem::Damaged;
        let report = PartReport { part, problem };
        assert_eq!(read_part(&beyond), [report], "{pointer} {beyond}");
    }
}

#[test]
fn a_direction_that_a_plan_takes_can_be_written() {
    let size = Length::from_millimetres(10.0);
    for (radians, is_taken) in [(7.0, true), (1e306, true), (1e307, false), (-1e308, false)] {
        let start = Pose::new(DVec2::ZERO, Angle::from_radians(radians));
        let text = DrawingShape::Text(Label {
            start,
            text_size: size,
            text: "Depot".to_owned(),
        });
        let straight = Curve::straight(start, size).ok();
        let path = straight.and_then(|straight| DrawingPath::new(vec![straight]));
        let shapes = [Some(text), path.map(DrawingShape::Path)];
        let written = shapes.map(|shape| {
            let layer = ObjectId::FIRST;
            let drawing = DrawingObject::new(layer.next()?, layer, shape?.into());
            let plan = TrackPlan::default().with_drawings([drawing]).ok()?;
            let project = Project::from_parts(ProjectSettings::default(), [], plan).unwrap();
            Some(storage().write(&project).is_ok())
        });
        assert_eq!(written, [is_taken.then_some(true); 2], "{radians}");
    }
}

#[test]
fn a_bezier_without_a_finite_length_is_damage() {
    for points in [
        json!([[0, 0], [1e308, 1e308], [-1e308, 1e308], [0, 0]]),
        json!([[1.1e308, -5e307], [8e307, 0], [0, 377_000], [9e199, 0]]),
        json!([[0, 0], [1e160, 3e160], [-2e160, 1e160], [1e160, 0]]),
    ] {
        let curve = json!({ "kind": "bezier", "pointsMm": points });
        let path = json!({ "kind": "path", "curves": [curve] });
        let file = with_value(3, "/drawings/0/shape", &path);
        assert_eq!(damaged(&file).len(), 1, "{points}");
    }
}

#[test]
fn a_file_holds_so_many_attachments() {
    let with = |count: usize| {
        changed(|entries| {
            entries.truncate(4);
            let mut attached = vec![sample::attachment()];
            let more = (1..count).map(|number| number.to_string());
            attached.extend(more.map(|text| Attachment::new(text.as_bytes(), "txt").unwrap()));
            let values: Vec<_> = attached.iter().map(AttachmentValue::from).collect();
            for (value, attachment) in values.iter().zip(&attached) {
                entries.push((value.name.clone(), attachment.content().to_vec()));
            }
            edit_manifest(entries, |manifest| manifest.attachments = values);
        })
    };
    let most = Project::MOST_ATTACHMENTS;
    assert_eq!(read(&with(most)).unwrap().access, Access::Editable);
    assert_eq!(read(&with(most + 1)), Err(ReadError::TooLarge));
}
