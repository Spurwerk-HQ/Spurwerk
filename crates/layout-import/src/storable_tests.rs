// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a layout holds that a Project cannot store.

use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::LONGEST_TEXT;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::DrawingShape;
use spwk_track::api::Group;
use spwk_track::api::ImportedAs;
use spwk_track::api::Label;
use spwk_track::api::Marker;
use spwk_track::api::NewDrawing;
use spwk_track::api::Note;
use spwk_track::api::TrackBed;

use crate::api::LayoutImport;
use crate::api::Suggestions;

const LINE: usize = 7;

fn imported(layout: &ImportedLayout) -> LayoutImport {
    LayoutImport::new(layout, &Catalogue::default(), Suggestions::Confirmed).unwrap()
}

/// Imports what `layout` makes of a text that is as long as a Project stores and of one that is
/// longer by one, and checks that only the longer one is told as `kind`.
fn check(kind: &LayoutProblemKind, line: Option<usize>, layout: impl Fn(String) -> ImportedLayout) {
    let problems = |length: usize| imported(&layout("ä".repeat(length))).problems().to_vec();
    assert_eq!(problems(LONGEST_TEXT), []);
    let told = LayoutProblem {
        line,
        kind: kind.clone(),
    };
    assert_eq!(problems(LONGEST_TEXT + 1), [told]);
}

fn named(number: String) -> Arc<ImportedAs> {
    Arc::new(ImportedAs {
        tool: "Example tool".to_owned(),
        brand: String::new(),
        number,
        name: String::new(),
    })
}

fn with_piece(position: String, label: Option<String>) -> ImportedLayout {
    let way = Curve::between(DVec2::ZERO, DVec2::X).unwrap();
    let ends = vec![way.start().reversed(), way.end()];
    let geometry = TrackGeometry::new(ends, [(position, vec![vec![way]])]).unwrap();
    let piece = ImportedPiece {
        line: LINE,
        label: label.map(named),
        suggestion: None,
        scale: Scale::new(87.0),
        shape: ImportedShape::Ways(geometry),
        layer: 0,
        heights: [].into(),
        bed: TrackBed::default(),
    };
    ImportedLayout {
        pieces: vec![piece],
        ..ImportedLayout::default()
    }
}

fn with_drawing(shape: DrawingShape) -> ImportedLayout {
    let drawing = ImportedDrawing {
        line: LINE,
        layer: 0,
        drawing: shape.into(),
    };
    ImportedLayout {
        drawings: vec![drawing],
        ..ImportedLayout::default()
    }
}

fn words(text: String) -> DrawingShape {
    DrawingShape::Text(Label {
        start: Pose::default(),
        text_size: Length::from_millimetres(10.0),
        text,
    })
}

#[test]
fn a_text_that_is_too_long_is_cut_and_told() {
    let cut = LayoutProblemKind::CutText;
    let with_layer = |name: String| ImportedLayout {
        layers: vec![ImportedLayer {
            name,
            is_visible: true,
            is_locked: false,
            is_module: false,
            colour: None,
        }],
        ..ImportedLayout::default()
    };
    check(&cut, None, with_layer);
    let import = imported(&with_layer("ä".repeat(LONGEST_TEXT + 1)));
    let name = &import.project().track().layers()[0].name;
    assert_eq!(name.chars().count(), LONGEST_TEXT);

    check(&cut, Some(LINE), |position| with_piece(position, None));
    check(&cut, Some(LINE), |text| with_drawing(words(text)));
    let note = |text| {
        DrawingShape::Note(Note {
            at: DVec2::ZERO,
            text,
            link: None,
            files: Vec::new(),
        })
    };
    check(&cut, Some(LINE), |text| with_drawing(note(text)));
    let group = |text| {
        DrawingShape::Group(Group {
            figures: vec![NewDrawing::from(words(text))],
            imported_as: None,
        })
    };
    check(&cut, Some(LINE), |text| with_drawing(group(text)));
}

#[test]
fn a_text_loses_what_disguises_it() {
    let disguised = || "a\u{202e}b\u{7}\nc".to_owned();
    let mut layout = with_piece(disguised(), Some(disguised()));
    layout.drawings = with_drawing(words(disguised())).drawings;
    layout.layers = vec![ImportedLayer {
        name: disguised(),
        is_visible: true,
        is_locked: false,
        is_module: false,
        colour: None,
    }];
    layout.title = disguised();
    let import = imported(&layout);
    assert_eq!(import.problems(), []);
    let project = import.project();
    assert_eq!(project.settings().title(), "ab c");
    let track = project.track();
    assert_eq!(track.layers()[0].name, "ab c");
    let piece = track.pieces().next().unwrap();
    assert_eq!(piece.imported_as, Some(named("ab c".to_owned())));
    let position = &piece.geometry.as_deref().unwrap().positions()[0];
    assert_eq!(position.name, "ab\nc");
    let drawing = track.drawings().next().unwrap();
    assert_eq!(drawing.shape, words("ab\nc".to_owned()));
}

#[test]
fn an_article_whose_number_is_too_long_has_none() {
    let long = LayoutProblemKind::LongLabel;
    check(&long, Some(LINE), |number| {
        with_piece(String::new(), Some(number))
    });
    let import = imported(&with_piece(
        String::new(),
        Some("9".repeat(LONGEST_TEXT + 1)),
    ));
    let piece = import.project().track().pieces().next().unwrap();
    assert_eq!(piece.imported_as, None);
    assert_eq!(import.groups()[0].label, None);

    let group = |number| {
        DrawingShape::Group(Group {
            figures: vec![NewDrawing::from(words("Shed".to_owned()))],
            imported_as: Some(named(number)),
        })
    };
    check(&long, Some(LINE), |number| with_drawing(group(number)));
    let marker = |number| {
        DrawingShape::Marker(Marker {
            at: DVec2::ZERO,
            imported_as: named(number),
        })
    };
    check(&long, Some(LINE), |number| with_drawing(marker(number)));
    let import = imported(&with_drawing(marker("9".repeat(LONGEST_TEXT + 1))));
    assert_eq!(import.markers(), 1);
}

#[test]
fn a_drawing_of_which_nothing_can_be_seen_is_left_out() {
    let mut layout = with_drawing(DrawingShape::Line([DVec2::ONE; 2]));
    layout
        .drawings
        .extend(with_drawing(words("Shed".to_owned())).drawings);
    let import = imported(&layout);
    assert_eq!(import.drawings(), 1);
    assert_eq!(import.left_out().get(&LeftOut::Drawings), Some(&1));
}

#[test]
fn a_gauge_that_no_track_can_have_is_told() {
    for (gauge, is_kept) in [
        (2_000.0, true),
        (2_000.1, false),
        (f64::NAN, false),
        (0.0, false),
    ] {
        let layout = ImportedLayout {
            gauge: Some(Length::from_millimetres(gauge)),
            ..ImportedLayout::default()
        };
        let import = imported(&layout);
        assert_eq!(
            import.project().settings().gauge().is_some(),
            is_kept,
            "{gauge}"
        );
        let kinds = import.problems().iter().map(|one| &one.kind);
        let told = kinds.filter(|kind| **kind == LayoutProblemKind::NoGauge);
        assert_eq!(told.count(), usize::from(!is_kept), "{gauge}");
    }
}
