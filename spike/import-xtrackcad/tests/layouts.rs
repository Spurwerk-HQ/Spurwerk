// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Imports the synthetic layouts of `tests/data` and checks every kind of object.

use std::io::{Cursor, Write};

use proptest::prelude::{ProptestConfig, any, proptest};
use spwk_spike_import_xtrackcad::{
    ArticleRef, DrawingUse, EndRef, FindingReason, ImportError, ImportPlan, ImportSummary, Joint,
    Limits, Point, RecordProblem, ScaleTable, Segment, TrackKind, TrackSource, import_layout,
};
use thiserror as _;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

const VERSION_7: &str = include_str!("data/version-7.xtc");
const VERSION_10: &str = include_str!("data/version-10.xtc");
const VERSION_12: &str = include_str!("data/version-12.xtc");
const NEAR_MM: f64 = 0.01;

fn scales() -> ScaleTable {
    ScaleTable::parse("SCALE TEST, 100.0, 0.5")
}

fn plan(layout: &str) -> ImportPlan {
    import_layout(layout.as_bytes(), &scales(), &Limits::default()).unwrap()
}

fn reasons(plan: &ImportPlan) -> Vec<&FindingReason> {
    plan.findings.iter().map(|finding| &finding.reason).collect()
}

fn assert_paths_meet_their_ends(plan: &ImportPlan) {
    for track in &plan.tracks {
        for path in &track.paths {
            let mut position = track.ends[path.from_end].position;
            for segment in &path.segments {
                assert!(segment.start().distance_mm(position) < NEAR_MM, "line {}", track.line);
                position = segment.end();
            }
            if let Some(end) = path.to_end {
                let end = track.ends[end].position;
                assert!(end.distance_mm(position) < NEAR_MM, "line {}", track.line);
            }
        }
    }
}

fn joint(first: (usize, usize), second: (usize, usize)) -> Joint {
    let end = |(track, end)| EndRef { track, end };
    Joint { first: end(first), second: end(second) }
}

#[test]
fn version_10_is_imported_without_a_finding() {
    let plan = plan(VERSION_10);
    assert_eq!(plan.findings, []);
    assert_eq!(plan.title, "Synthetic\nVersion ten");
    assert_eq!(plan.note.as_deref(), Some("About the layout."));
    assert_eq!(plan.vehicles, 2);
    assert_eq!(plan.scale.map(|scale| scale.gauge_mm), Some(12.7));
    let room = plan.room.unwrap();
    assert!(room.distance_mm(Point { x_mm: 2438.4, y_mm: 1219.2 }) < NEAR_MM);
    assert_paths_meet_their_ends(&plan);
}

#[test]
fn version_10_keeps_every_connection() {
    let plan = plan(VERSION_10);
    assert_eq!(plan.joints, [joint((0, 0), (1, 1)), joint((0, 1), (2, 0)), joint((2, 1), (3, 0))]);
    assert_eq!(ImportSummary::new(&plan).open_ends, 3);
}

#[test]
fn a_turnout_keeps_its_article_and_its_positions() {
    let plan = plan(VERSION_10);
    let turnout = &plan.tracks[2];
    assert_eq!(turnout.kind, TrackKind::Turnout);
    assert_eq!(
        turnout.source,
        TrackSource::Article(ArticleRef {
            brand: "Maker".to_owned(),
            number: "T-1".to_owned(),
            name: "Left 9\" Turnout".to_owned(),
        })
    );
    let ways: Vec<_> = turnout
        .paths
        .iter()
        .map(|path| (path.from_end, path.to_end, path.position.as_deref()))
        .collect();
    assert_eq!(ways, [(0, Some(1), Some("Normal")), (0, Some(2), Some("Reverse"))]);
}

#[test]
fn directions_and_heights_follow_spurwerks_conventions() {
    let plan = plan(VERSION_10);
    let [west, east] = plan.tracks[0].ends.as_slice() else {
        panic!("a straight has two ends");
    };
    assert_eq!((west.direction_deg, east.direction_deg), (180.0, 0.0));
    assert_eq!((west.height_mm, east.height_mm), (Some(50.8), None));
}

#[test]
fn layers_keep_their_state_and_missing_ones_are_added() {
    let plan = plan(VERSION_10);
    let layers: Vec<_> = plan
        .layers
        .iter()
        .map(|layer| (layer.name.as_deref(), layer.is_visible, layer.is_locked))
        .collect();
    assert_eq!(layers, [(Some("Main"), true, false), (None, false, true), (None, true, false)]);
    assert_eq!(plan.tracks[1].layer, 1);
    assert!(plan.tracks[1].is_hidden);
}

#[test]
fn drawings_are_sorted_by_use_and_texts_become_labels() {
    let plan = plan(VERSION_10);
    let uses: Vec<_> =
        plan.drawings.iter().map(|drawing| (drawing.purpose, drawing.segments.len())).collect();
    assert_eq!(
        uses,
        [
            (DrawingUse::Sketch, 1),
            (DrawingUse::Structure, 4),
            (DrawingUse::Sketch, 1),
            (DrawingUse::TableEdge, 1),
            (DrawingUse::Benchwork, 1),
        ]
    );
    let texts: Vec<_> = plan.labels.iter().map(|label| label.text.as_str()).collect();
    assert_eq!(texts, ["Two\nlines", "STRAIGHT into the shed\n  mind the gap", "Upper End"]);
}

#[test]
fn version_12_reads_its_own_records() {
    let plan = plan(VERSION_12);
    assert_paths_meet_their_ends(&plan);
    assert_eq!(plan.joints, [joint((0, 0), (1, 0))]);
    let height_mm = plan.tracks[0].ends[0].height_mm.unwrap();
    assert!((height_mm - 38.1).abs() < NEAR_MM);
    assert_eq!(plan.tracks[1].ends[1].height_mm, None);
    let [Segment::Arc { sweep_deg, .. }] = plan.tracks[1].paths[0].segments.as_slice() else {
        panic!("a helix is one arc");
    };
    assert!((sweep_deg + 90.0 + 720.0).abs() < 1e-9, "{sweep_deg}");
    assert_eq!(plan.tracks[2].paths, plan.tracks[0].paths);
    assert_eq!(plan.labels[0].text, "Quoted\nnote");
    assert_eq!(
        reasons(&plan),
        [
            &FindingReason::NotImported("SIGNAL".to_owned()),
            &FindingReason::NotImported("SENSOR".to_owned()),
        ]
    );
}

#[test]
fn version_7_reads_a_crossing_and_a_table_edge() {
    let plan = plan(VERSION_7);
    assert_eq!(plan.findings, []);
    assert_paths_meet_their_ends(&plan);
    assert_eq!(plan.tracks[0].kind, TrackKind::Crossing);
    assert!(!plan.tracks[0].is_hidden);
    assert_eq!(plan.joints, [joint((0, 1), (1, 0))]);
    assert_eq!(plan.drawings[0].purpose, DrawingUse::TableEdge);
}

#[test]
fn a_damaged_object_is_a_finding_and_the_rest_is_kept() {
    let damaged = VERSION_10.replace("\tE 35.638135", "\tE x");
    let plan = plan(&damaged);
    assert_eq!(plan.tracks.len(), 3);
    assert_eq!(
        reasons(&plan),
        [
            &FindingReason::Damaged(RecordProblem::Number("x")),
            &FindingReason::LooseEnd { end: 1, neighbour: 3 },
            &FindingReason::LooseEnd { end: 0, neighbour: 3 },
        ]
    );
}

#[test]
fn a_cut_off_file_and_an_unknown_scale_are_findings() {
    let cut_off = VERSION_7.strip_suffix("END\n").unwrap();
    let plan =
        import_layout(cut_off.as_bytes(), &ScaleTable::default(), &Limits::default()).unwrap();
    assert_eq!(
        reasons(&plan),
        [&FindingReason::CutOff, &FindingReason::UnknownScale("TEST".to_owned())]
    );
}

#[test]
fn a_gap_between_joined_ends_is_a_finding() {
    let apart = VERSION_7.replace("\tT 1 5.000000 1.000000", "\tT 1 5.000000 0.800000");
    let plan = plan(&apart);
    let [FindingReason::Gap { end: 1, gap_mm }] = reasons(&plan)[..] else {
        panic!("{:?}", plan.findings);
    };
    assert!((gap_mm - 5.08).abs() < 1e-9);
    assert_eq!(plan.joints.len(), 1);
}

#[test]
fn other_files_and_versions_are_refused() {
    let import = |bytes: &[u8]| import_layout(bytes, &scales(), &Limits::default());
    assert!(matches!(import(b""), Err(ImportError::NotALayout)));
    assert!(matches!(import(b"CONTENTS Some library"), Err(ImportError::NotALayout)));
    assert!(matches!(import(b"VERSION 13 6.0"), Err(ImportError::UnsupportedVersion(13))));
}

#[test]
fn every_limit_is_enforced() {
    let limits = Limits::default;
    for (limits, name) in [
        (Limits { layout_bytes: 100, ..limits() }, "layout size"),
        (Limits { line_bytes: 20, ..limits() }, "line length"),
        (Limits { objects: 2, ..limits() }, "objects"),
        (Limits { lines_per_object: 3, ..limits() }, "lines per object"),
    ] {
        let result = import_layout(VERSION_10.as_bytes(), &scales(), &limits);
        assert!(
            matches!(result, Err(ImportError::LimitExceeded(found)) if found == name),
            "{name}: {result:?}"
        );
    }
}

fn archive(entries: &[(&str, &str)]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in entries {
        writer.start_file(*name, SimpleFileOptions::default()).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn an_archive_gives_the_same_plan_as_its_layout() {
    let bytes = archive(&[("manifest.json", "{}"), ("layout.xtc", VERSION_12)]);
    let from_archive = import_layout(&bytes, &scales(), &Limits::default()).unwrap();
    assert_eq!(from_archive, plan(VERSION_12));
}

#[test]
fn an_archive_is_bounded_and_needs_one_layout() {
    let none = archive(&[("manifest.json", "{}")]);
    let two = archive(&[("a.xtc", VERSION_7), ("b.xtc", VERSION_7)]);
    for (bytes, count) in [(&none, 0), (&two, 2)] {
        let result = import_layout(bytes, &scales(), &Limits::default());
        assert!(matches!(result, Err(ImportError::ArchiveLayouts(found)) if found == count));
    }
    let entries = Limits { archive_entries: 1, ..Limits::default() };
    assert!(matches!(
        import_layout(&two, &scales(), &entries),
        Err(ImportError::LimitExceeded("archive entries"))
    ));
    let size = Limits { layout_bytes: VERSION_7.len() - 1, ..Limits::default() };
    assert!(matches!(
        import_layout(&archive(&[("a.xtc", VERSION_7)]), &scales(), &size),
        Err(ImportError::LimitExceeded("layout size"))
    ));
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Overwrites a stretch of a valid layout, so that the damage reaches every parser.
    #[test]
    fn damaged_files_never_panic(
        sample in 0..3_usize,
        place in any::<proptest::sample::Index>(),
        noise in proptest::collection::vec(any::<u8>(), 0..40),
    ) {
        let mut bytes = [VERSION_7, VERSION_10, VERSION_12][sample].as_bytes().to_vec();
        let start = place.index(bytes.len());
        let end = (start + noise.len()).min(bytes.len());
        bytes.splice(start..end, noise);
        drop(import_layout(&bytes, &scales(), &Limits::default()));
    }
}
