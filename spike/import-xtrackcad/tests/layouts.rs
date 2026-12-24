// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Imports the synthetic layouts of `tests/data` and checks every kind of object.

use std::io::{Cursor, Write};

use proptest::prelude::{ProptestConfig, any, proptest};
use spwk_spike_import_xtrackcad::{
    ArticleRef, Attachment, CalendarDate, Colour, DrawingUse, EndRef, FindingReason, ImportError,
    ImportPlan, ImportSummary, Joint, Limits, LineType, LineWidth, Omission, Point, RecordProblem,
    ScaleTable, Segment, TimberProfile, TrackKind, TrackSource, VehicleKind, import_layout,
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
    assert_eq!(plan.vehicles.len(), 2);
    assert_eq!(plan.scale.map(|scale| scale.gauge_mm), Some(12.7));
    let room = plan.room.unwrap();
    assert!(room.distance_mm(Point { x_mm: 2438.4, y_mm: 1219.2 }) < NEAR_MM);
    assert_paths_meet_their_ends(&plan);
}

#[test]
fn version_10_keeps_every_connection() {
    let plan = plan(VERSION_10);
    assert_eq!(plan.joints, [joint((0, 0), (1, 1)), joint((0, 1), (2, 0)), joint((2, 1), (3, 0))]);
    assert_eq!(ImportSummary::new(&plan).open_ends, 5);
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
        plan.drawings.iter().map(|drawing| (drawing.purpose, drawing.shapes.len())).collect();
    assert_eq!(
        uses,
        [
            (DrawingUse::Sketch, 1),
            (DrawingUse::Structure, 1),
            (DrawingUse::Sketch, 1),
            (DrawingUse::TableEdge, 1),
            (DrawingUse::Benchwork, 1),
        ]
    );
    let texts: Vec<_> = plan.labels.iter().map(|label| label.text.as_str()).collect();
    assert_eq!(texts, ["Two\nlines", "STRAIGHT into the shed\n  mind the gap", "Upper End"]);
}

#[test]
fn drawings_keep_colour_line_width_and_filling() {
    let plan = plan(VERSION_10);
    let shape = |drawing: usize, shape: usize| &plan.drawings[drawing].shapes[shape];
    let roof = shape(1, 0);
    assert_eq!(roof.style.colour, Colour { red: 255, green: 0, blue: 0 });
    assert!(roof.style.is_filled);
    let curves =
        roof.segments.iter().filter(|curve| matches!(curve, Segment::Bezier { .. })).count();
    assert_eq!((roof.segments.len(), curves), (5, 1));
    let circle = shape(2, 0);
    assert_eq!(circle.style.colour, Colour { red: 0, green: 255, blue: 0 });
    assert_eq!((circle.style.width, circle.style.is_filled), (LineWidth::Millimetres(12.7), true));
    let edge = shape(3, 0);
    assert_eq!((edge.style.width, edge.style.is_filled), (LineWidth::Heavy, false));
}

#[test]
fn the_line_type_of_a_drawing_or_building_holds_for_its_shapes() {
    let line_type =
        |plan: &ImportPlan, drawing: usize| plan.drawings[drawing].shapes[0].style.line_type;
    let ten = plan(VERSION_10);
    assert_eq!(
        [1, 2, 3].map(|drawing| line_type(&ten, drawing)),
        [LineType::Solid, LineType::DashDot, LineType::DashDot,]
    );
    // 16 marks a mirrored building.
    let dashed = plan(&VERSION_10.replace("STRUCTURE 5 7 0", "STRUCTURE 5 7 17"));
    assert_eq!(line_type(&dashed, 1), LineType::Dashed);
}

#[test]
fn an_unknown_line_type_becomes_solid_and_is_counted() {
    let unknown = plan(&VERSION_10.replace("DRAW 6 0 3", "DRAW 6 0 7"));
    assert_eq!(unknown.drawings[2].shapes[0].style.line_type, LineType::Solid);
    assert!(unknown.omitted.iter().any(|omitted| omitted == (Omission::DisplayOption, 1)));
}

#[test]
fn an_unknown_corner_type_is_a_finding() {
    let unknown = plan(&VERSION_10.replace("\t\t2.000000 1.000000 2", "\t\t2.000000 1.000000 5"));
    assert_eq!(reasons(&unknown), [&FindingReason::Damaged(RecordProblem::Number("corner type"))]);
}

#[test]
fn a_layer_has_settings_only_where_it_does_not_inherit_them() {
    let layers = plan(VERSION_12).layers;
    assert_eq!(layers[0].settings, None);
    let settings = layers[1].settings.unwrap();
    assert!((settings.smallest_radius_mm.unwrap() - 304.8).abs() < NEAR_MM);
    assert_eq!(settings.largest_grade_percent, Some(2.5));
    let sleepers = settings.sleepers;
    for (measure, expected) in
        [(sleepers.length_mm, 15.24), (sleepers.width_mm, 2.54), (sleepers.spacing_mm, 5.08)]
    {
        assert!((measure - expected).abs() < NEAR_MM, "{measure}, not {expected}");
    }
}

#[test]
fn benchwork_names_its_timber() {
    let plan = plan(VERSION_10);
    let timber = plan.drawings[4].shapes[0].timber.unwrap();
    assert_eq!((timber.width_in, timber.height_in), (1, 1));
    assert_eq!((timber.profile, timber.position), (TimberProfile::Rectangular, 1));
    assert_eq!(plan.drawings[3].shapes[0].timber, None);
}

#[test]
fn a_text_keeps_its_look_and_turns_clockwise_in_the_file() {
    let plan = plan(VERSION_10);
    let style = plan.labels[0].style.unwrap();
    assert!((style.height_mm - 3.175).abs() < NEAR_MM);
    assert!((style.rotation_deg - 270.0).abs() < NEAR_MM);
    assert_eq!(style.colour, Colour { red: 0, green: 0, blue: 255 });
    assert!(style.is_framed);
    assert_eq!(plan.labels[1].style, None);
}

#[test]
fn layers_keep_colour_module_flag_and_links() {
    let ten = plan(VERSION_10);
    assert_eq!(ten.layers[0].colour, Some(Colour { red: 0, green: 0, blue: 255 }));
    assert_eq!((ten.layers[1].colour, ten.layers[1].is_module), (None, true));
    assert_eq!((ten.layers[2].colour, ten.layers[2].is_module), (None, false));
    let twelve = plan(VERSION_12);
    assert_eq!((&twelve.layers[0].linked, &twelve.layers[1].linked), (&vec![1], &vec![]));
}

#[test]
fn a_turntable_keeps_its_pit_and_its_bridge() {
    let plan = plan(VERSION_10);
    let track = plan.tracks.last().unwrap();
    assert_eq!((track.kind, track.ends.len()), (TrackKind::Turntable, 2));
    let pit = track.turntable.unwrap();
    assert!(pit.centre.distance_mm(Point { x_mm: 1524.0, y_mm: 762.0 }) < NEAR_MM);
    assert!((pit.radius_mm - 114.3).abs() < NEAR_MM);
    assert_eq!(pit.bridge_end, Some(1));
}

#[test]
fn track_keeps_roadbed_bridge_and_missing_sleepers() {
    let look = |layout: &str, track: usize| {
        let look = plan(layout).tracks[track].look;
        (look.has_sleepers, look.is_on_bridge, look.has_roadbed)
    };
    assert_eq!(look(VERSION_12, 0), (true, false, false));
    assert_eq!(look(VERSION_12, 1), (true, false, true));
    let bridge = VERSION_12.replace("TEST 18 ", "TEST 14 ");
    assert_eq!(look(&bridge, 1), (false, true, false));
    assert_eq!(look(VERSION_7, 0), (true, false, false));
}

#[test]
fn a_link_is_kept_and_a_document_only_by_its_name() {
    let plan = plan(VERSION_12);
    let [quoted, link, document] = plan.labels.as_slice() else {
        panic!("{:?}", plan.labels);
    };
    assert_eq!(quoted.attachment, None);
    assert_eq!(link.text, "The plan");
    let address = "https://example.org/plan".to_owned();
    assert_eq!(link.attachment, Some(Attachment::Web(address)));
    assert_eq!(document.text, "Wiring");
    assert_eq!(document.attachment, Some(Attachment::Document("wiring.pdf".to_owned())));
}

#[test]
fn vehicles_become_candidates_for_the_collection() {
    let ten = plan(VERSION_10);
    let [wagon, noted] = ten.vehicles.as_slice() else {
        panic!("{:?}", ten.vehicles);
    };
    assert_eq!((wagon.scale_name.as_str(), wagon.model.brand.as_str()), ("TEST", "Maker"));
    assert_eq!((wagon.model.name.as_str(), wagon.model.number.as_str()), ("Green", "W-1"));
    assert_eq!(wagon.model.railway, "Railway");
    assert_eq!(wagon.model.reporting_mark, "RW");
    assert_eq!(wagon.model.vehicle_number, "12 34");
    assert_eq!(wagon.model.kind, Some(VehicleKind::Passenger));
    assert!((wagon.model.length_mm - 163.83).abs() < NEAR_MM);
    assert_eq!((wagon.purchase_price, wagon.value, wagon.condition), (Some(13.56), None, Some(80)));
    assert_eq!(wagon.purchased, Some(CalendarDate { year: 1999, month: 1, day: 2 }));
    assert_eq!((wagon.serviced, wagon.note.as_ref()), (None, None));
    assert_eq!(noted.note.as_deref(), Some("Really a W-3\nSTRAIGHT from the shop"));
    let engine = &plan(VERSION_12).vehicles[0];
    assert_eq!(engine.note.as_deref(), Some("Runs\nwell"));
    assert_eq!(engine.model.kind, Some(VehicleKind::Steam));
    assert_eq!(engine.model.bogie_distance_mm, None);
}

#[test]
fn what_is_left_out_on_purpose_is_counted() {
    let count = |layout: &str| plan(layout).omitted.iter().collect::<Vec<_>>();
    assert_eq!(
        count(VERSION_10),
        [
            (Omission::MapScale, 1),
            (Omission::ActiveLayer, 1),
            (Omission::LayerOffMap, 1),
            (Omission::VehiclePosition, 1),
        ]
    );
    assert_eq!(
        count(VERSION_12),
        [
            (Omission::MapScale, 1),
            (Omission::LayerSetting, 1),
            (Omission::DerivedHeight, 1),
            (Omission::VehicleAppearance, 1),
        ]
    );
    let coloured = VERSION_7.replace("\tS 0 0.000000 0", "\tS 255 0.000000 0");
    let moved = coloured.replace("\tD 0.000000 0", "\tD 1.000000 0");
    assert_eq!(
        count(&moved),
        [(Omission::MapScale, 1), (Omission::TrackAppearance, 1), (Omission::LabelPlacement, 1),]
    );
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
            &FindingReason::DocumentToAttach("wiring.pdf".to_owned()),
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
    assert_eq!(plan.tracks.len(), 4);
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
