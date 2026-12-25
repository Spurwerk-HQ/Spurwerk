// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What differs between the versions of the layout format.

use glam::DVec2;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Colour;
use spwk_track::api::DrawingShape;
use spwk_track::api::Label;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;

use crate::api::XtrackcadLayoutImporter;

const INCH: f64 = 25.4;

/// A layout in H0 of this version with these lines.
fn layout(version: u32, lines: &str) -> ImportedLayout {
    let file = format!("VERSION {version}\nSCALE HO\n{lines}\nEND$TRACKS\n");
    XtrackcadLayoutImporter.read(file.as_bytes()).unwrap()
}

fn is_near(point: DVec2, inches: [f64; 2]) -> bool {
    point.distance(DVec2::from_array(inches) * INCH) < 1e-6
}

/// The length of the first way of a piece in inches.
fn length(layout: &ImportedLayout, piece: usize) -> f64 {
    let ImportedShape::Ways(shape) = &layout.pieces[piece].shape else {
        panic!("{:?}", layout.pieces[piece]);
    };
    shape.routes().next().unwrap().length().inches()
}

fn line(layout: &ImportedLayout) -> [DVec2; 2] {
    let DrawingShape::Line(ends) = layout.drawings[0].drawing.shape else {
        panic!("{:?}", layout.drawings);
    };
    ends
}

fn text(layout: &ImportedLayout) -> &Label {
    let DrawingShape::Text(label) = &layout.drawings[0].drawing.shape else {
        panic!("{:?}", layout.drawings);
    };
    label
}

#[test]
fn every_version_up_to_the_newest_is_read() {
    for version in 1..=13 {
        assert_eq!(layout(version, "").problems, [], "{version}");
    }
    for version in ["0", "14", "x"] {
        let refused = XtrackcadLayoutImporter.read(format!("VERSION {version} 9.9").as_bytes());
        let expected = ImportError::OtherVersion(version.to_owned());
        assert_eq!(refused, Err(expected));
    }
}

#[test]
fn track_of_every_version_joins() {
    // A straight and a quarter circle about (4, 2).
    let oldest = "STRAIGHT 1 HO 1\n\tE 0 0 270\n\tT 2 4 0 90\n\tEND\n\
        CURVE 2 HO 1 4 2 2\n\tT 1 4 0 270\n\tE 6 2 0\n\tEND";
    let old = "STRAIGHT 1 0 0 0 0 HO 2\n\tE 0 0 270\n\tT 2 4 0 90\n\tEND\n\
        CURVE 2 0 0 0 0 HO 2 4 2 2 0 0 0\n\tT 1 4 0 270\n\tE 6 2 0\n\tEND";
    let new = "STRAIGHT 1 0 0 0 0 HO 2\n\tE 0 0 270\n\tT 2 4 0 90\n\tEND\n\
        CURVE 2 0 0 0 0 HO 2 4 2 0 2 0 0 0\n\tT 1 4 0 270\n\tE 6 2 0\n\tEND";
    for (versions, lines) in [(1..=2, oldest), (3..=8, old), (9..=13, new)] {
        for version in versions {
            let layout = layout(version, lines);
            assert_eq!(layout.problems, [], "{version}");
            assert_eq!(layout.left_out.get(&LeftOut::TrackLook), None, "{version}");
            assert_eq!(layout.joints.len(), 1, "{version}");
            assert!((length(&layout, 0) - 4.0).abs() < 1e-6, "{version}");
            let quarter = std::f64::consts::PI;
            assert!((length(&layout, 1) - quarter).abs() < 1e-6, "{version}");
        }
    }
}

#[test]
fn a_turnout_of_every_version_stands_in_its_place() {
    let body = "\tE 5 1 0\n\tE 5 -3 180\n\tP \"Normal\" 1\n\tS 0 0 0 0 4 0\n\tEND";
    for (version, head) in [
        (2, "TURNOUT 1 HO 1 5 1 90 \"M\tS\tX\""),
        (8, "TURNOUT 1 0 0 0 0 HO 2 5 1 90 \"M\tS\tX\""),
        (13, "TURNOUT 1 0 0 0 0 HO 2 5 1 0 90 \"M\tS\tX\""),
    ] {
        let layout = layout(version, &format!("{head}\n{body}"));
        assert_eq!(layout.problems, [], "{version}");
        assert!((length(&layout, 0) - 4.0).abs() < 1e-6, "{version}");
        let label = layout.pieces[0].label.as_ref().unwrap();
        assert_eq!(label.number, "X", "{version}");
    }
}

#[test]
fn drawings_and_texts_of_every_version_stand_in_their_place() {
    let body = "\n\tL 255 0 0 0 2 0\n\tEND";
    for (version, head) in [
        (2, "DRAW 1 5 1 90"),
        (8, "DRAW 1 0 0 0 5 1 90"),
        (8, "DRAW 1 0 0 0 0 5 1 90"),
        (13, "DRAW 1 0 0 0 0 5 1 0 90"),
    ] {
        let [from, to] = line(&layout(version, &format!("{head}{body}")));
        assert!(is_near(from, [5.0, 1.0]), "{version}: {from}");
        assert!(is_near(to, [5.0, -1.0]), "{version}: {to}");
    }
    for (version, head) in [
        (2, "TABLEEDGE 1 3 4 3 8"),
        (8, "TABLEEDGE 1 0 0 0 0 3 4 3 8"),
        (13, "TABLEEDGE 1 0 0 0 0 3 4 0 3 8 0"),
    ] {
        let [from, to] = line(&layout(version, head));
        assert!(is_near(from, [3.0, 4.0]), "{version}: {from}");
        assert!(is_near(to, [3.0, 8.0]), "{version}: {to}");
    }
    for (version, head, colour) in [
        (2, "TEXT 3 4 \"Yard\" 72", [0; 3]),
        (2, "TEXT 3 4 90 \"Yard\" 72", [0; 3]),
        (8, "TEXT 1 0 0 0 0 3 4 \"Yard\" 72", [0; 3]),
        (8, "TEXT 1 0 0 0 0 3 4 90 \"Yard\" 72", [0; 3]),
        (13, "TEXT 1 0 255 0 0 3 4 90 \"Yard\" 72", [0, 0, 255]),
    ] {
        let layout = layout(version, head);
        let label = text(&layout);
        assert_eq!(label.text, "Yard", "{version}");
        assert!(is_near(label.start.position, [3.0, 4.0]), "{version}");
        let look = layout.drawings[0].drawing.look;
        assert_eq!(look.colour, Some(Colour(colour)), "{version}");
        assert_eq!(layout.left_out.get(&LeftOut::View), None, "{version}");
    }
}

#[test]
fn a_building_of_every_version_stands_in_its_place() {
    let body = "\n\tL 255 0 0 0 2 0\n\tEND";
    for (version, head) in [
        (2, "STRUCTURE 1 HO 1 5 1 90 \"M\tShed\t9\""),
        (3, "STRUCTURE 1 0 0 0 HO 2 5 1 90 \"M\tShed\t9\""),
        (5, "STRUCTURE 1 0 0 0 HO 2 5 1 90 \"M\tShed\t9\""),
        (6, "STRUCTURE 1 0 0 0 0 HO 2 5 1 90 \"M\tShed\t9\""),
        (13, "STRUCTURE 1 0 0 0 0 HO 2 5 1 0 90 \"M\tShed\t9\""),
    ] {
        let layout = layout(version, &format!("{head}{body}"));
        assert_eq!(layout.problems, [], "{version}");
        let DrawingShape::Group(group) = &layout.drawings[0].drawing.shape else {
            panic!("{version}: {:?}", layout.drawings);
        };
        assert_eq!(group.imported_as.as_ref().unwrap().name, "Shed");
        let DrawingShape::Line([from, _]) = group.figures[0].shape else {
            panic!("{version}: {group:?}");
        };
        assert!(is_near(from, [5.0, 1.0]), "{version}: {from}");
    }
}

#[test]
fn the_third_number_of_a_building_tells_the_pattern_of_its_lines() {
    let line = |numbers: &str| {
        let lines = format!(
            "STRUCTURE 1 0 {numbers} HO 2 5 1 0 90 \"M\tShed\t9\"\n\tL 255 0 0 0 2 0\n\tEND$SEGS"
        );
        let layout = layout(12, &lines);
        let DrawingShape::Group(group) = &layout.drawings[0].drawing.shape else {
            panic!("{:?}", layout.drawings);
        };
        let is_told = layout.left_out.contains_key(&LeftOut::View);
        (group.figures[0].look.line, is_told)
    };
    assert_eq!(line("0 0 0"), (LineType::Solid, false));
    assert_eq!(line("0 0 1"), (LineType::Dashed, false));
    assert_eq!(line("2 0 0"), (LineType::Solid, true));
}

#[test]
fn a_layout_without_a_version_is_one_of_the_oldest() {
    let file =
        "# A comment\nTITLE1 Old\nSCALE HO\nSTRAIGHT 1 HO 1\n\tE 0 0 270\n\tE 4 0 90\n\tEND\nEND\n";
    let layout = XtrackcadLayoutImporter.read(file.as_bytes()).unwrap();
    assert_eq!(layout.title, "Old");
    assert_eq!(layout.problems, []);
    assert!((length(&layout, 0) - 4.0).abs() < 1e-6);
    for other in [
        "CONTENTS Track\n",
        "TURNOUT HO \"M\tS\t1\"\n\tEND\n",
        "Hello\n",
    ] {
        let refused = XtrackcadLayoutImporter.read(other.as_bytes());
        assert_eq!(refused, Err(ImportError::OtherKind), "{other}");
    }
}

#[test]
fn lines_of_an_object_need_no_indentation() {
    let lines = "STRAIGHT 1 0 0 0 0 HO 2\nE4 0 0 270 0 0 0 0 0 0 0 0\n# between\nE 4 0 90\nEND$SEGS\n\
        DRAW 2 0 0 0 0 0 0 0 0\nF3 0 0 3\n0 0 0\n4 0 0\n4 4 0\nEND$SEGS";
    let layout = layout(12, lines);
    assert_eq!(layout.problems, []);
    assert!((length(&layout, 0) - 4.0).abs() < 1e-6);
    assert_eq!(layout.drawings.len(), 1);
}

#[test]
fn notes_before_version_12_may_be_links_and_documents() {
    let note = |version, lines: &str| {
        let layout = layout(version, lines);
        let DrawingShape::Note(note) = &layout.drawings[0].drawing.shape else {
            panic!("{:?}", layout.drawings);
        };
        assert!(is_near(note.at, [3.0, 4.0]), "{version}");
        (note.clone(), layout.problems)
    };
    let (plain, _) = note(2, "NOTE 3 4 6\nHello\n    END");
    assert_eq!(plain.text, "Hello");
    let head = "NOTE 1 0 0 0 3 4 0 9\n";
    let (link, _) = note(
        11,
        &format!("{head}--|--1--|--https://example.org/a The plan\n    END"),
    );
    assert_eq!(link.text, "The plan");
    assert_eq!(link.link.unwrap().as_str(), "https://example.org/a");
    let (document, problems) = note(
        11,
        &format!("{head}--|--2--|--\"C:\\x y\\a.pdf\" Wiring\n    END"),
    );
    assert_eq!(document.text, "Wiring\na.pdf");
    let missing = LayoutProblemKind::MissingDocument("a.pdf".to_owned());
    assert_eq!(problems[0].kind, missing);
}

#[test]
fn layers_before_version_9_count_their_colours() {
    let line = "LAYERS 0 1 0 1 4 0 0 0 0 \"Main\"";
    let colour = |version, line| layout(version, line).layers[0].colour;
    assert_eq!(colour(8, line), Some(Colour([0, 0, 255])));
    assert_eq!(colour(9, line), Some(Colour([0, 0, 4])));
    let beyond = "LAYERS 0 1 0 1 56 0 0 0 0 \"Main\"";
    assert_eq!(colour(8, beyond), Some(Colour([0; 3])));
}

#[test]
fn version_13_groups_layers() {
    let lines = "LAYERGROUP DEFINE 0 \"Yard\"\nLAYERGROUP MEMBERS 0 \"1;2\"\nMANAGENOTES \"To do\"";
    let layout = layout(13, lines);
    assert_eq!(layout.problems, []);
    assert_eq!(layout.left_out[&LeftOut::LayerSettings], 2);
}

#[test]
fn a_polygon_tells_the_kind_of_its_corners_from_segment_version_4_on() {
    let area = |kind: &str| {
        let lines =
            format!("DRAW 1 0 0 0 0 0 0 0 0\n\t{kind}\n\t\t0 0 2\n\t\t4 0 2\n\t\t4 4 2\n\tEND");
        let layout = layout(12, &lines);
        assert_eq!(layout.problems, []);
        let DrawingShape::Path(path) = &layout.drawings[0].drawing.shape else {
            panic!("{:?}", layout.drawings);
        };
        path.curves().len()
    };
    assert_eq!(area("F 0 0 3"), 3);
    assert_eq!(area("F3 0 0 3"), 3);
    // Two rounded corners meet on each short side, and a line joins them on the long one.
    assert_eq!(area("F4 0 0 3 0"), 4);
    assert_eq!(area("F5 0 0 3 0"), 4);
}

#[test]
fn a_drawing_may_approximate_its_curves() {
    let lines = "DRAW 1 0 0 0 0 0 0 0 0\n\tH3 0 0.0 0 0 1 0 2 1 3 1\n\tSUBSEGS\n\
        \tA3 0 0.0 9 0 0 0 0 9\n\tSUBSEND\n\tEND$SEGS";
    let layout = layout(12, lines);
    assert_eq!(layout.problems, []);
    assert_eq!(layout.drawings.len(), 1);
}

#[test]
fn a_curve_has_a_pattern() {
    let lines = "BZRLIN 1 0 0 255 0.0 HO 2 0 0 1 0 2 1 3 1 1 0 0\n\tEND$SEGS";
    let look = layout(12, lines).drawings[0].drawing.look;
    assert_eq!(look.line, LineType::Dashed);
}

#[test]
fn a_width_without_a_point_counts_pixels() {
    let width = |width: &str| {
        let lines = format!("DRAW 1 0 0 0 0 0 0 0 0\n\tL3 0 {width} 0 0 0 1 0 0\n\tEND$SEGS");
        layout(12, &lines).drawings[0].drawing.look.width
    };
    assert_eq!(width("2"), LineWidth::Usual);
    assert_eq!(width("2.0"), LineWidth::Real(Length::from_inches(2.0)));
}

#[test]
fn an_easement_may_be_part_of_a_turnout() {
    let lines = "TURNOUT 1 0 0 0 0 HO 2 0 0 0 0 \"M\tE\tX\"\n\tE 0 0 270\n\tE 8 0.426667 80.90972\n\
        \tP \"Normal\" 1\n\tJ3 0 0.0 0 0 0 90 0 8 20 10 1\n\tEND$SEGS";
    let layout = layout(12, lines);
    assert_eq!(layout.problems, []);
    assert!((length(&layout, 0) - 8.0).abs() < 0.1);
}

#[test]
fn a_way_may_have_gaps_that_xtrackcad_closes() {
    let lines = |gap: f64| {
        format!(
            "TURNOUT 1 0 0 0 0 HO 2 0 0 0 0 \"M\tS\tX\"\n\tE 0 0 270\n\tE 4 0 90\n\
             \tP \"Normal\" 1 2\n\tS 0 0 0 0 2 0\n\tS 0 0 {} 0 4 0\n\tEND$SEGS",
            2.0 + gap
        )
    };
    assert_eq!(layout(12, &lines(0.09)).problems, []);
    let problems = layout(12, &lines(0.11)).problems;
    assert_eq!(problems[0].kind, LayoutProblemKind::BrokenWays);
}

#[test]
fn a_text_on_a_ground_loses_it() {
    for (behind, is_told) in [("", false), (" 0 16777215", false), (" 1 255", true)] {
        let lines = format!("DRAW 1 0 0 0 0 0 0 0 0\n\tZ 0 0 0 0 0 12 \"a\"{behind}\n\tEND$SEGS");
        let layout = layout(13, &lines);
        assert_eq!(layout.problems, []);
        assert_eq!(layout.left_out.contains_key(&LeftOut::TextLook), is_told);
    }
}
