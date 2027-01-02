// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeSet;
use std::path::Path;

use glam::DVec2;
use jsonschema::Validator;
use serde_json::Value;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curvature;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::Exporter;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_prices::api::PriceList;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::check_exporter;
use spwk_testkit::api::sample_drawings;
use spwk_testkit::api::sample_project;
use spwk_testkit::api::sample_track_articles;
use spwk_track::api::BedChange;
use spwk_track::api::Cover;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;
use spwk_track::api::Support;

use crate::api::OmrifExporter;
use crate::api::OmrifImporter;

/// The distance between the articles of the sample.
const ROW: f64 = 700.0;

/// One article of every kind, turned and beside each other.
fn articles() -> Project {
    let mut editor = Editor::new(Project::default());
    for (row, article) in (0_u8..).zip(sample_track_articles()) {
        let place = DVec2::new(-150.0, f64::from(row) * ROW);
        let placement = Placement::new(place, Angle::from_degrees(37.0 * f64::from(row)));
        let place = Command::PlaceArticle {
            article: article.into(),
            placement,
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
    }
    editor.project().clone()
}

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

/// Three joined pieces of free track: a straight, a curve of 270 degrees and a transition; the
/// first joint is insulated, the curve climbs, and the last piece is hidden on a bridge.
fn line() -> Project {
    let start = Pose::new(DVec2::new(5000.0, -300.0), Angle::from_degrees(20.0));
    let straight = Curve::straight(start, mm(200.0)).unwrap();
    let wide = Angle::from_degrees(270.0);
    let curve = Curve::arc(straight.end(), mm(400.0), Side::Right, wide).unwrap();
    let bend = Curvature::from_radius(mm(400.0), Side::Right);
    let transition = Curve::clothoid(curve.end(), mm(300.0), bend, Curvature::STRAIGHT).unwrap();
    let mut editor = Editor::new(Project::default());
    for curve in [straight, curve, transition] {
        let place = Command::PlaceFree {
            curves: vec![curve],
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
    }
    let ids: Vec<_> = editor
        .project()
        .track()
        .pieces()
        .map(|piece| piece.id)
        .collect();
    let end = |piece: usize, index| EndpointRef {
        piece: ids[piece],
        index: EndpointIndex(index),
    };
    let last = || BTreeSet::from([ids[2]]);
    let mut commands = Vec::new();
    for (one, other) in [(end(0, 1), end(1, 0)), (end(1, 1), end(2, 0))] {
        if !editor.project().track().is_connected(one) {
            commands.push(Command::Connect(one, other));
        }
    }
    commands.extend([
        Command::Insulate(end(0, 1), Insulation::Left),
        Command::SetHeight(end(1, 0), Some(Length::ZERO)),
        Command::SetHeight(end(1, 1), Some(mm(40.0))),
        Command::ChangeBed {
            pieces: last(),
            change: BedChange::Cover(Cover::Hidden),
        },
        Command::ChangeBed {
            pieces: last(),
            change: BedChange::Support(Support::Bridge),
        },
    ]);
    for command in commands {
        editor.execute(command).unwrap();
    }
    editor.project().clone()
}

fn export(project: &Project) -> Vec<u8> {
    let source = ExportSource {
        project,
        catalogue: &Catalogue::default(),
        prices: &PriceList::default(),
        listed: &ListedParts::default(),
        language: "en-GB",
    };
    OmrifExporter.export(source).unwrap()
}

fn json(project: &Project) -> Value {
    serde_json::from_slice(&export(project)).unwrap()
}

fn import(project: &Project) -> ImportedLayout {
    OmrifImporter.read(&export(project)).unwrap()
}

#[test]
fn the_exporter_keeps_the_rules_of_its_port() {
    let projects = [
        Project::default(),
        sample_project(),
        sample_drawings(),
        articles(),
        line(),
    ];
    check_exporter(&OmrifExporter, &projects).unwrap();
}

#[test]
fn every_file_conforms_to_the_published_schema() {
    let schema = Path::new(env!("CARGO_MANIFEST_DIR"));
    let schema = schema.join("tests/data/OMRIFSchema.v1.0.json");
    let schema = std::fs::read_to_string(schema).unwrap();
    let schema: Value = serde_json::from_str(schema.trim_start_matches('\u{feff}')).unwrap();
    let validator = Validator::new(&schema).unwrap();
    for project in [Project::default(), sample_project(), articles(), line()] {
        let file = json(&project);
        let errors: Vec<_> = validator
            .iter_errors(&file)
            .map(|error| error.to_string())
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
    }
    assert!(!validator.is_valid(&serde_json::json!({ "layout": {} })));
}

#[test]
fn every_kind_of_track_has_its_name() {
    let file = json(&articles());
    let parts = file["layout"]["parts"].as_array().unwrap();
    let part = |part: &Value| {
        let attributes = &part["attributes"];
        let label = attributes["label"].as_str().unwrap().rsplit(' ').next();
        (
            label.unwrap().to_owned(),
            attributes["type"].as_str().unwrap().to_owned(),
        )
    };
    let parts: Vec<_> = parts.iter().map(part).collect();
    let parts: Vec<_> = parts
        .iter()
        .map(|(one, other)| (one.as_str(), other.as_str()))
        .collect();
    let expected = [
        ("G230", "straight"),
        ("R360", "curve"),
        ("WL", "turnout-left"),
        ("WR", "turnout-right"),
        ("BWL", "turnout-left"),
        ("K15", "crossing"),
        ("EKW", "slipswitch"),
        ("DKW", "slipswitch"),
        ("DS", "turntable"),
        ("SB", "transfertable"),
        ("F900", "flex"),
        ("W3", "threeway"),
    ];
    assert_eq!(parts, expected);
}

/// The ways of a shape: their ends, the length and the middle, moved by `offset`.
fn ways(geometry: &TrackGeometry, offset: DVec2) -> BTreeSet<(Vec<usize>, [i64; 3])> {
    let ways = geometry.routes().map(|route| {
        let mut ends = [route.from(), route.to()]
            .map(|end| end.unwrap().0)
            .to_vec();
        ends.sort_unstable();
        let length = route.length();
        let mut left = length * 0.5;
        let mut middle = route.curves()[0].start().position;
        for curve in route.curves() {
            if left >= Length::ZERO {
                middle = curve.pose_at(left).position;
            }
            left = left - curve.length();
        }
        let middle = middle + offset;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "tenths of a millimetre are few"
        )]
        let tenths = |value: f64| (value * 10.0).round() as i64;
        (ends, [length.millimetres(), middle.x, middle.y].map(tenths))
    });
    ways.collect()
}

#[test]
fn track_comes_back_as_it_was() {
    for project in [articles(), line()] {
        let layout = import(&project);
        let track = project.track();
        let placed = |piece: usize| {
            let piece = track.pieces().nth(piece).unwrap();
            piece.geometry.as_ref().unwrap().placed(piece.placement)
        };
        let offset = layout.pieces[0].shape.ends()[0].position - placed(0).endpoints()[0].position;
        assert_eq!(layout.pieces.len(), track.pieces().len());
        for (number, piece) in layout.pieces.iter().enumerate() {
            let ImportedShape::Ways(shape) = &piece.shape else {
                panic!("{piece:?}");
            };
            let original = placed(number);
            for (one, other) in shape.endpoints().iter().zip(original.endpoints()) {
                assert!(one.position.distance(other.position + offset) < 0.001);
                let kink = (one.direction - other.direction).normalised();
                assert!(kink.degrees().abs() < 0.001, "{one:?} {other:?}");
            }
            assert_eq!(shape.endpoints().len(), original.endpoints().len());
            let (found, expected) = (ways(shape, -offset), ways(&original, DVec2::ZERO));
            for ((ends, found), (known, expected)) in found.iter().zip(&expected) {
                assert_eq!(ends, known);
                let is_near = |(one, other): (&i64, &i64)| (one - other).abs() <= 1;
                assert!(
                    found.iter().zip(expected).all(is_near),
                    "{found:?} {expected:?}"
                );
            }
            assert_eq!(found.len(), expected.len());
        }
    }
}

#[test]
fn the_slips_open_the_ways_that_they_had() {
    let project = articles();
    let layout = import(&project);
    for number in [5, 6, 7] {
        let ImportedShape::Ways(shape) = &layout.pieces[number].shape else {
            panic!("{number}");
        };
        let original = project.track().pieces().nth(number).unwrap();
        let open = |shape: &TrackGeometry| -> BTreeSet<Vec<_>> {
            let positions = shape.positions().iter().map(|position| {
                let ends = position.routes.iter().map(|way| {
                    let mut ends = [way.from(), way.to()];
                    ends.sort_unstable();
                    ends
                });
                let mut ends: Vec<_> = ends.collect();
                ends.sort_unstable();
                ends
            });
            positions.collect()
        };
        assert_eq!(open(shape), open(original.geometry.as_ref().unwrap()));
    }
}

#[test]
fn joints_heights_beds_and_sections_come_back() {
    let layout = import(&line());
    assert_eq!(layout.joints.len(), 2);
    let insulated: Vec<_> = layout.joints.iter().map(|joint| joint.insulation).collect();
    assert_eq!(insulated, [Insulation::Both, Insulation::None]);
    let heights = &layout.pieces[1].heights;
    assert_eq!(heights[&0], Length::ZERO);
    assert_eq!(heights[&1], mm(40.0));
    assert_eq!(layout.pieces[2].bed.cover, Cover::Hidden);
    assert_eq!(layout.pieces[2].bed.support, Support::Bridge);

    let file = json(&line());
    let sections = file["layout"]["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0]["length"], 200.0);
    // The curve is written in halves, whose joint lies halfway up.
    let halves = file["layout"]["parts"][1]["routes"][0]["route"]
        .as_array()
        .unwrap();
    assert_eq!(halves.len(), 2);
    assert_eq!(halves[0]["p2"][2], 20.0);
    assert_eq!(halves[0]["angle"], -135.0);
}

#[test]
fn a_buffer_stop_keeps_its_open_track() {
    let curve = Curve::between(DVec2::ZERO, DVec2::new(50.0, 0.0)).unwrap();
    let way = vec![(String::new(), vec![vec![curve]])];
    let geometry = TrackGeometry::new(vec![curve.start().reversed()], way).unwrap();
    let mut article = sample_track_articles().pop().unwrap();
    article.track.geometry = geometry;
    let mut editor = Editor::new(Project::default());
    let place = Command::PlaceArticle {
        article: article.into(),
        placement: Placement::default(),
        layer: ObjectId::FIRST,
    };
    editor.execute(place).unwrap();
    let file = json(editor.project());
    let part = &file["layout"]["parts"][0];
    assert_eq!(part["attributes"]["type"], "buffer");
    assert_eq!(part["endpoint-ids"], serde_json::json!([0, 1]));
    assert_eq!(part["drawing"]["lines"][0]["width"], 16.5);
    let layout = import(editor.project());
    assert_eq!(layout.pieces[0].shape.ends().len(), 1);
}

/// The sample of the fuzz target.
const LINE: &[u8] = include_bytes!("../../../fuzz/corpus/omrif/line.omrif");

#[test]
fn an_exported_file_is_read_later() {
    let layout = OmrifImporter.read(LINE).unwrap();
    assert_eq!((layout.pieces.len(), layout.joints.len()), (3, 2));
    // The format says neither scale nor gauge.
    let problems = layout.problems.iter().map(|problem| &problem.kind);
    assert!(problems.eq([&LayoutProblemKind::NoScale]));
}
