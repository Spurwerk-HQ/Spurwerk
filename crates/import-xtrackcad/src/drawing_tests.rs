// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use glam::DVec2;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::WebAddress;
use spwk_track::api::Colour;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::Laid;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;
use spwk_track::api::NewDrawing;
use spwk_track::api::Note;
use spwk_track::api::Profile;
use spwk_track::api::Purpose;
use spwk_track::api::Timber;

use crate::api::XtrackcadLayoutImporter;

const DRAWINGS: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/drawings.xtc");
const VERSION_10: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-10.xtc");
const INCH: f64 = 25.4;

fn read(file: &str) -> ImportedLayout {
    XtrackcadLayoutImporter.read(file.as_bytes()).unwrap()
}

/// The figures of a drawing, or itself.
fn figures(drawing: &NewDrawing) -> &[NewDrawing] {
    if let DrawingShape::Group(group) = &drawing.shape {
        &group.figures
    } else {
        std::slice::from_ref(drawing)
    }
}

/// Every figure, text and note.
fn drawn(layout: &ImportedLayout) -> Vec<&NewDrawing> {
    let drawings = layout.drawings.iter();
    drawings.flat_map(|drawn| figures(&drawn.drawing)).collect()
}

fn is_near(point: DVec2, inches: [f64; 2]) -> bool {
    point.distance(DVec2::from_array(inches) * INCH) < 1e-6
}

fn path(shape: &DrawingShape) -> &DrawingPath {
    let DrawingShape::Path(path) = shape else {
        panic!("{shape:?}");
    };
    path
}

fn notes(layout: &ImportedLayout) -> Vec<&Note> {
    let shapes = layout.drawings.iter().map(|drawn| &drawn.drawing.shape);
    let mut notes = Vec::new();
    for shape in shapes {
        if let DrawingShape::Note(note) = shape {
            notes.push(note);
        }
    }
    notes
}

#[test]
fn a_drawing_keeps_its_place_and_shape() {
    let layout = read(DRAWINGS);
    let drawn = drawn(&layout);
    // The origin lies at (10, 0) and is turned by 90 degrees clockwise.
    assert!(
        matches!(drawn[0].shape, DrawingShape::Line([from, to])
            if is_near(from, [10.0, 0.0]) && is_near(to, [10.0, -4.0])),
        "{:?}",
        drawn[0]
    );
    let arc = path(&drawn[1].shape).curves();
    assert!(is_near(arc[0].start().position, [12.0, 0.0]));
    assert!(is_near(arc[0].end().position, [10.0, -2.0]));
    for (place, centre, size) in [(2, [10.0, 0.0], 4.0), (3, [15.0, -5.0], 2.0)] {
        let DrawingShape::Ellipse(frame) = &drawn[place].shape else {
            panic!("{:?}", drawn[place]);
        };
        assert!(is_near(frame.centre.position, centre));
        assert!((frame.width.inches() - size).abs() < 1e-9);
        assert!((frame.height.inches() - size).abs() < 1e-9);
    }
    let bezier = path(&drawn[4].shape).curves();
    assert!(is_near(bezier[0].end().position, [11.0, -3.0]));
}

#[test]
fn a_polygon_keeps_its_corners_and_whether_it_is_closed() {
    let layout = read(DRAWINGS);
    let drawn = drawn(&layout);
    let shapes = drawn[5..8].iter().map(|drawing| {
        let path = path(&drawing.shape);
        (
            path.curves().len(),
            path.is_closed(),
            drawing.look.is_filled,
        )
    });
    // The rounded corners add a curve each.
    let expected = [(5, true, true), (2, false, false), (3, true, false)];
    assert_eq!(shapes.collect::<Vec<_>>(), expected);
}

#[test]
fn a_drawing_keeps_its_look() {
    let layout = read(DRAWINGS);
    let drawn = drawn(&layout);
    let look = |place: usize| {
        let look = drawn[place].look;
        (look.colour.unwrap().0, look.width, look.line)
    };
    let real = |inches: f64| LineWidth::Real(Length::from_inches(inches));
    for (place, expected) in [
        (0, ([0, 0, 255], LineWidth::Usual, LineType::Solid)),
        (1, ([0, 255, 0], real(0.05), LineType::Solid)),
        (2, ([0, 255, 0], LineWidth::Heavy, LineType::Solid)),
        (5, ([224, 127, 78], LineWidth::Usual, LineType::Dashed)),
        (8, ([0, 0, 0], LineWidth::Usual, LineType::Centre)),
        (12, ([0, 0, 255], real(0.25), LineType::Solid)),
    ] {
        assert_eq!(look(place), expected, "{place}");
    }
}

#[test]
fn a_text_keeps_its_size_and_direction() {
    let layout = read(DRAWINGS);
    let drawn = drawn(&layout);
    let label = |place: usize| {
        let DrawingShape::Text(label) = &drawn[place].shape else {
            panic!("{:?}", drawn[place]);
        };
        assert_eq!(drawn[place].look.colour, Some(Colour([0, 0, 255])));
        label
    };
    let turned = label(9);
    assert_eq!(turned.text, "Two\nlines");
    assert!(is_near(turned.start.position, [6.0, 42.0]));
    assert!((turned.start.direction.degrees() + 90.0).abs() < 1e-9);
    assert!((turned.text_size.inches() - 0.25).abs() < 1e-9);
    let loose = label(14);
    assert_eq!(loose.text, "Loose text");
    assert!((loose.text_size.inches() - 1.0).abs() < 1e-9);
}

#[test]
fn a_note_keeps_its_text_and_link() {
    let layout = read(DRAWINGS);
    let notes = notes(&layout);
    let said: Vec<_> = notes
        .iter()
        .map(|note| {
            let link = note.link.as_ref().map(WebAddress::as_str);
            (note.text.as_str(), link)
        })
        .collect();
    assert_eq!(
        said,
        [
            ("Quoted\nnote", None),
            ("The plan", Some("https://example.org/plan")),
            ("Old plan\nftp://example.org/plan", None),
            ("Wiring\nwiring.pdf", None),
            ("About the layout", None),
        ]
    );
    assert!(is_near(notes[0].at, [5.0, 6.0]));
    assert!(is_near(notes[4].at, [0.0, 0.0]));

    let old = read(VERSION_10);
    let texts = self::notes(&old).into_iter().map(|note| &*note.text);
    let texts: Vec<_> = texts.collect();
    assert_eq!(
        texts,
        [
            "STRAIGHT into the shed\n  mind the gap",
            "About the layout."
        ]
    );
}

#[test]
fn a_document_is_asked_for_by_its_name_alone() {
    let layout = read(DRAWINGS);
    let problems: Vec<_> = layout
        .problems
        .iter()
        .map(|problem| &problem.kind)
        .collect();
    let document = LayoutProblemKind::MissingDocument("wiring.pdf".to_owned());
    assert_eq!(problems, [&document]);
    assert!(!format!("{layout:?}").contains("someone"));
}

#[test]
fn the_texts_of_a_layout_are_shown_as_they_are_written() {
    let plain = read(DRAWINGS);
    for text in ["wiring.pdf", "Loose text", "Quoted", "About the layout"] {
        let (first, rest) = text.split_at(3);
        for disguise in ['\u{202e}', '\u{1}'] {
            let file = DRAWINGS.replace(text, &format!("{first}{disguise}{rest}"));
            assert_ne!(file, DRAWINGS);
            assert_eq!(read(&file), plain, "{text}");
        }
    }
}

#[test]
fn drawings_lie_on_their_layers() {
    let layout = read(DRAWINGS);
    let names: Vec<_> = layout.layers.iter().map(|layer| &*layer.name).collect();
    // The file does not describe the layers 7 and 9.
    assert_eq!(names, ["Main", "", ""]);
    let on = |line| {
        let drawn = layout
            .drawings
            .iter()
            .filter(move |drawn| drawn.line == line);
        let drawn = drawn.map(|drawn| (drawn.layer, figures(&drawn.drawing).len()));
        drawn.collect::<Vec<_>>()
    };
    let line_of = |start: &str| {
        let mut lines = DRAWINGS.lines();
        lines.position(|line| line.starts_with(start)).unwrap() + 1
    };
    assert_eq!(on(line_of("DRAW 1 ")), [(0, 5)]);
    assert_eq!(on(line_of("DRAW 2 ")), [(1, 3)]);
    assert_eq!(on(line_of("NOTE 11 ")), [(2, 1)]);
}

#[test]
fn what_a_drawing_loses_is_counted() {
    let left_out: Vec<_> = read(DRAWINGS).left_out.into_iter().collect();
    assert_eq!(left_out, [(LeftOut::Drawings, 1), (LeftOut::TextFrames, 1)]);
}

#[test]
fn a_line_keeps_what_it_stands_for() {
    let purposes = |file: &str| {
        let layout = read(file);
        let purposes = drawn(&layout).into_iter().map(|drawing| drawing.purpose);
        let purposes: Vec<_> = purposes.filter(|one| *one != Purpose::Sketch).collect();
        (purposes, layout.left_out.get(&LeftOut::Timber).copied())
    };
    let inches = |width: f64, height: f64, profile, laid| {
        let [width, height] = [width, height].map(Length::from_inches);
        Purpose::Benchwork(Some(Timber {
            profile,
            width,
            height,
            laid,
        }))
    };
    let edge = Purpose::TableEdge;
    for (code, benchwork, lost) in [
        (
            "131585",
            inches(1.0, 1.0, Profile::Rectangular, Laid::Flat),
            None,
        ),
        (
            "265217",
            inches(2.0, 6.0, Profile::Rectangular, Laid::Flat),
            None,
        ),
        (
            "17041408",
            inches(2.0, 4.0, Profile::LGirder, Laid::OnEdge),
            None,
        ),
        ("0", Purpose::Benchwork(None), None),
        ("", Purpose::Benchwork(None), None),
        ("255", Purpose::Benchwork(None), Some(1)),
        ("4294967295", Purpose::Benchwork(None), Some(1)),
    ] {
        let file = DRAWINGS.replace("131585", code);
        assert_eq!(
            purposes(&file),
            (vec![edge, benchwork, edge], lost),
            "{code}"
        );
    }
}

#[test]
fn a_building_is_one_object_that_keeps_its_name() {
    let layout = read(VERSION_10);
    let building = &layout.drawings[0].drawing;
    let DrawingShape::Group(group) = &building.shape else {
        panic!("{building:?}");
    };
    assert_eq!(building.purpose, Purpose::Building);
    let title = group.imported_as.as_ref().map(|own| own.title());
    assert_eq!(title.as_deref(), Some("Maker S-1 Shed"));
    let look = group.figures[0].look;
    assert_eq!(
        (look.colour, look.is_filled),
        (Some(Colour([255, 0, 0])), true)
    );
    // The origin lies at (10, 30) and is turned by 90 degrees clockwise.
    let first = path(&group.figures[0].shape).curves()[0];
    assert!(is_near(first.start().position, [10.0, 30.0]));
    assert!(is_near(first.end().position, [10.0, 28.0]));

    let one = DRAWINGS.replace(
        "TEXT 9 0 255",
        "STRUCTURE 20 0 0 0 1 HO 2 0 0 0 0 \"\"\n\tL3 0 0 0 0 0 1 0 0\n\tEND$SEGS\nTEXT 9 0 255",
    );
    let layout = read(&one);
    let mut buildings = layout.drawings.iter().map(|drawn| &drawn.drawing);
    let nameless = buildings.find(|one| one.purpose == Purpose::Building);
    let DrawingShape::Group(group) = &nameless.unwrap().shape else {
        panic!("{nameless:?}");
    };
    assert_eq!(group.imported_as, None);
    assert_eq!(group.figures[0].look.line, LineType::Dashed);
}

#[test]
fn a_drawing_with_very_many_lines_becomes_several_groups() {
    let line = "\tL3 255 0.000000 0.000000 0.000000 0 4.000000 0.000000 0\n";
    let layout = read(&DRAWINGS.replace(line, &line.repeat(20_000)));
    let sizes = layout
        .drawings
        .iter()
        .map(|drawn| figures(&drawn.drawing).len());
    let sizes: Vec<_> = sizes.take(3).collect();
    assert_eq!(sizes, [10_000, 10_000, 4]);
}

#[test]
fn a_damaged_part_leaves_the_rest_of_a_drawing() {
    let whole = drawn(&read(DRAWINGS)).len();
    for (from, to, lost) in [
        ("L3 255", "L3 blue", 1),
        ("L3 255", "K3 255", 1),
        ("4.000000 0.000000 1", "4.000000 0.000000 9", 1),
        (
            "F4 14712654 0.000000 4",
            "F4 14712654 0.000000 4000000000",
            1,
        ),
        ("DRAW 3 0 5", "DRAW 3 0 7", 1),
        ("NOTE 11 9", "NOTE 11 x", 1),
    ] {
        assert!(DRAWINGS.contains(from), "{from}");
        let layout = read(&DRAWINGS.replacen(from, to, 1));
        let mut kinds = layout.problems.iter().map(|problem| &problem.kind);
        assert!(
            kinds.any(|kind| *kind == LayoutProblemKind::Damaged),
            "{to}"
        );
        assert_eq!(drawn(&layout).len(), whole - lost, "{to}");
    }
}
