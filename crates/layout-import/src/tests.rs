// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::ImportedJoint;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_project::api::ArticleUse;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_testkit::api::sample_track_articles;
use spwk_track::api::Connection;
use spwk_track::api::Cover;
use spwk_track::api::DrawingLook;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::EndpointRef;
use spwk_track::api::ImportedAs;
use spwk_track::api::Insulation;
use spwk_track::api::LineType;
use spwk_track::api::NewDrawing;
use spwk_track::api::Note;
use spwk_track::api::Purpose;
use spwk_track::api::Refusal;
use spwk_track::api::Source;
use spwk_track::api::TrackBed;
use spwk_track::api::TrackPlan;

use crate::api::LayoutImport;
use crate::api::LayoutImportError;
use crate::api::Recognition;
use crate::api::Suggestions;

fn source() -> ThirdPartySource {
    ThirdPartySource {
        tool: "Example tool".to_owned(),
        collection: "Example H0".to_owned(),
        licence: None,
        version: "1".to_owned(),
    }
}

fn catalogue() -> Catalogue {
    let articles = sample_track_articles().into_iter().map(|article| Article {
        origin: Origin::ThirdParty(source()),
        ..article
    });
    Catalogue::of(vec![Arc::new(ImportedSet::new(source(), articles))])
}

fn article(number: &str) -> Article {
    let mut articles = sample_track_articles().into_iter();
    let article = articles.find(|article| article.number().unwrap().number == number);
    article.unwrap()
}

/// A piece in the shape of the article `shape` that the file calls `number`.
fn piece(number: &str, shape: &str, placement: Placement) -> ImportedPiece {
    ImportedPiece {
        line: 1,
        label: (!number.is_empty()).then(|| {
            Arc::new(ImportedAs {
                tool: "Example tool".to_owned(),
                brand: "example".to_owned(),
                number: number.to_owned(),
                name: "Track".to_owned(),
            })
        }),
        suggestion: None,
        scale: Scale::new(87.1),
        shape: ImportedShape::Ways(article(shape).track.geometry.placed(placement)),
        layer: 0,
        heights: BTreeMap::new(),
        bed: TrackBed::default(),
    }
}

#[test]
fn a_recognised_piece_keeps_its_heights_and_its_bed() {
    let mut layout = layout(["WL", "R1", ""]);
    let height = Length::from_millimetres(40.0);
    layout.pieces[0].heights = BTreeMap::from([(2, height)]);
    layout.pieces[0].bed.cover = Cover::Hidden;
    let import = imported(&layout).unwrap();
    let track = import.project().track();
    let turnout = track.pieces().next().unwrap();
    assert!(matches!(turnout.source, Source::Article(_)));
    assert_eq!(turnout.bed.cover, Cover::Hidden);
    let (end, known) = turnout.heights.first_key_value().unwrap();
    assert_eq!(*known, height);
    let place = turnout.endpoint(*end).unwrap().position;
    assert!(place.distance(layout.pieces[0].shape.ends()[2].position) < 1e-6);
    // The curve behind the diverging end is level.
    let far = track.heights();
    let curve = track.pieces().nth(1).unwrap();
    let ends = curve.endpoints().map(|(index, _)| EndpointRef {
        piece: curve.id,
        index,
    });
    for end in ends {
        assert!((far.at(end).unwrap() - height).abs() < Length::from_millimetres(1e-6));
    }
}

fn imported(layout: &ImportedLayout) -> Result<LayoutImport, LayoutImportError> {
    LayoutImport::new(layout, &catalogue(), Suggestions::Unconfirmed)
}

/// A turnout, a curve at its diverging end and a straight without a name at the other one.
fn layout(numbers: [&str; 3]) -> ImportedLayout {
    let start = Placement::new(DVec2::new(100.0, 50.0), Angle::from_degrees(30.0));
    let turnout = article("WL").track.geometry;
    let after = |end: usize| {
        let origin = spwk_geometry::api::Pose::default();
        Placement::aligning(origin, start.pose(turnout.endpoints()[end]))
    };
    let joint = |end, piece| {
        let ends = [(0, end), (piece, 0)].map(|(piece, end)| ImportedEnd { piece, end });
        ImportedJoint::new(ends)
    };
    let [first, second, third] = numbers;
    ImportedLayout {
        title: "Two\nlines".to_owned(),
        scale: Scale::new(87.1),
        pieces: vec![
            piece(first, "WL", start),
            piece(second, "G230", after(1)),
            piece(third, "R360", after(2)),
        ],
        joints: vec![joint(1, 1), joint(2, 2)],
        ..ImportedLayout::default()
    }
}

#[test]
fn a_piece_with_a_known_number_and_shape_refers_to_its_article() {
    let import = imported(&layout(["WL", "WL", "none"])).unwrap();
    let project = import.project();
    let sources: Vec<_> = project.track().pieces().map(|piece| piece.source).collect();
    assert_eq!(
        sources,
        [
            Source::Article(article("WL").id),
            Source::Free,
            Source::Free
        ]
    );
    let used: Vec<_> = project.used_articles().collect();
    assert!(
        matches!(used.as_slice(), [ArticleUse::Referenced(_)]),
        "{used:?}"
    );
    let labels = project
        .track()
        .pieces()
        .map(|piece| piece.imported_as.as_ref());
    let labels: Vec<_> = labels
        .map(|label| label.map(|label| &*label.number))
        .collect();
    assert_eq!(labels, [None, Some("WL"), Some("none")]);
}

#[test]
fn every_joint_is_kept_and_closes() {
    for numbers in [["WL", "G230", "R360"], ["", "", ""], ["WL", "", "R360"]] {
        let import = imported(&layout(numbers)).unwrap();
        let track = import.project().track();
        assert_eq!(track.connections().count(), 2);
        for connection in track.connections() {
            let [one, other] = connection.ends().map(|end| track.endpoint(end).unwrap());
            assert!(one.position.distance(other.position) < 1e-6);
        }
    }
}

#[test]
fn the_preview_counts_the_pieces_by_their_names() {
    let mut layout = layout(["WL", "WL", ""]);
    layout
        .pieces
        .push(piece("none", "G230", Placement::IDENTITY));
    layout
        .pieces
        .push(piece("none", "G230", Placement::IDENTITY));
    let import = imported(&layout).unwrap();
    let groups: Vec<_> = import
        .groups()
        .iter()
        .map(|group| (group.recognition, group.count))
        .collect();
    assert_eq!(
        groups,
        [
            (Recognition::OtherShape, 1),
            (Recognition::Unknown, 2),
            (Recognition::Nameless, 1),
            (Recognition::Article(article("WL").id), 1),
        ]
    );
}

#[test]
fn an_article_of_another_scale_is_another_article() {
    let mut layout = layout(["WL", "G230", "R360"]);
    for piece in &mut layout.pieces {
        piece.scale = Scale::new(160.0);
    }
    let import = imported(&layout).unwrap();
    let mut groups = import.groups().iter();
    assert!(groups.all(|group| group.recognition == Recognition::Unknown));
}

#[test]
fn ways_that_are_derived_are_told() {
    let mut layout = layout(["none", "WL", ""]);
    for piece in &mut layout.pieces {
        piece.shape = ImportedShape::Ends(piece.shape.ends().to_vec());
    }
    let import = imported(&layout).unwrap();
    assert_eq!(import.project().track().pieces().len(), 3);
    assert!(import.groups().iter().all(|group| group.is_derived));
}

#[test]
fn a_joint_keeps_its_insulation() {
    let mut layout = layout(["", "", ""]);
    layout.joints[0].insulation = Insulation::Right;
    let import = imported(&layout).unwrap();
    let track = import.project().track();
    let insulated: Vec<_> = track.connections().map(Connection::insulation).collect();
    let seen = |insulation| insulated.iter().filter(|one| **one == insulation).count();
    assert_eq!(seen(Insulation::None), 1);
    assert_eq!(seen(Insulation::Left) + seen(Insulation::Right), 1);
}

#[test]
fn a_piece_that_no_track_can_join_is_left_out_with_its_joints() {
    let mut layout = layout(["", "", ""]);
    let twice = layout.pieces[1].shape.ends()[0];
    layout.pieces[1].shape = ImportedShape::Ends(vec![twice, twice]);
    layout.pieces[1].line = 7;
    let import = imported(&layout).unwrap();
    assert_eq!(import.unshaped(), [7]);
    let track = import.project().track();
    assert_eq!((track.pieces().len(), track.connections().count()), (2, 1));
}

#[test]
fn layers_and_settings_are_taken_over() {
    let mut layout = layout(["", "", ""]);
    let layer = |name: &str| ImportedLayer {
        name: name.to_owned(),
        is_visible: name != "hidden",
        is_locked: name == "hidden",
        is_module: false,
        colour: None,
    };
    layout.layers = vec![layer("track"), layer("hidden")];
    layout.pieces[2].layer = 1;
    let import = imported(&layout).unwrap();
    let project = import.project();
    assert_eq!(project.settings().title(), "Two lines");
    assert_eq!(project.settings().scale(), Scale::new(87.1));
    let [track, hidden] = project.track().layers() else {
        panic!("{:?}", project.track().layers());
    };
    assert_eq!((&*track.name, track.is_visible), ("track", true));
    assert_eq!((hidden.is_visible, hidden.is_locked), (false, true));
    let layers: Vec<_> = project.track().pieces().map(|piece| piece.layer).collect();
    assert_eq!(layers, [track.id, track.id, hidden.id]);
}

#[test]
fn a_layout_that_contradicts_itself_is_refused() {
    let mut on_no_layer = layout(["", "", ""]);
    on_no_layer.pieces[0].layer = 3;
    let mut without_end = layout(["", "", ""]);
    without_end.joints[0].ends[0].end = 9;
    for layout in [on_no_layer, without_end] {
        let refused = imported(&layout).unwrap_err();
        assert!(matches!(refused, LayoutImportError::Track(_)), "{refused}");
    }
}

#[test]
fn more_track_than_a_plan_holds_is_too_much() {
    let straight = |index: u32| {
        let [from, to] = [index, index + 1].map(|x| DVec2::new(x.into(), 0.0));
        Curve::between(from, to).unwrap()
    };
    let way = (0..)
        .map(straight)
        .take(TrackGeometry::MOST_CURVES)
        .collect();
    let shape = TrackGeometry::new(Vec::new(), [(String::new(), vec![way])]).unwrap();
    let mut layout = layout(["", "", ""]);
    layout.joints.clear();
    let mut long = layout.pieces.swap_remove(0);
    long.shape = ImportedShape::Ways(shape);
    layout.pieces = vec![long; TrackPlan::MOST_CURVES / TrackGeometry::MOST_CURVES];
    assert!(imported(&layout).is_ok());
    layout.pieces.push(layout.pieces[0].clone());
    let refused = imported(&layout).unwrap_err();
    assert_eq!(refused, LayoutImportError::TooManyObjects);
}

#[test]
fn a_layout_has_a_limit_of_figures_and_curves_to_draw() {
    let there = Curve::between(DVec2::ZERO, DVec2::X).unwrap();
    let curves = [there, there.reversed()].into_iter().cycle();
    let path = DrawingPath::new(curves.take(9_999).collect()).unwrap();
    let drawn = ImportedDrawing {
        line: 1,
        layer: 0,
        drawing: DrawingShape::Path(path).into(),
    };
    let mut layout = ImportedLayout {
        drawings: vec![drawn; 100],
        ..ImportedLayout::default()
    };
    assert_eq!(imported(&layout).map(|import| import.drawings()), Ok(100));
    layout.drawings.push(ImportedDrawing {
        line: 2,
        layer: 0,
        drawing: DrawingShape::Line([DVec2::ZERO, DVec2::X]).into(),
    });
    let refused = imported(&layout).unwrap_err();
    assert_eq!(refused, LayoutImportError::TooManyObjects);
}

#[test]
fn drawings_and_notes_lie_on_their_layers() {
    let line = DrawingShape::Line([DVec2::ZERO, DVec2::new(100.0, 0.0)]);
    let look = DrawingLook {
        line: LineType::Dashed,
        ..DrawingLook::default()
    };
    let note = DrawingShape::Note(Note {
        at: DVec2::ONE,
        text: "Here".to_owned(),
        link: None,
        files: Vec::new(),
    });
    let layer = |name: &str| ImportedLayer {
        name: name.to_owned(),
        is_visible: true,
        is_locked: false,
        is_module: false,
        colour: None,
    };
    let drawn = |layer, drawing| ImportedDrawing {
        line: 1,
        layer,
        drawing,
    };
    let line = NewDrawing {
        shape: line,
        look,
        purpose: Purpose::TableEdge,
    };
    let layout = ImportedLayout {
        layers: vec![layer("Low"), layer("High")],
        drawings: vec![drawn(1, line), drawn(0, note.clone().into())],
        ..ImportedLayout::default()
    };
    let import = imported(&layout).unwrap();
    assert_eq!((import.drawings(), import.notes()), (1, 1));
    assert!(!import.is_empty());
    let track = import.project().track();
    let layers: Vec<_> = track.layers().iter().map(|layer| layer.id).collect();
    let [line, placed] = track.drawings().collect::<Vec<_>>()[..] else {
        panic!("{track:?}");
    };
    assert_eq!((line.layer, line.look), (layers[1], look));
    assert_eq!(line.purpose, Purpose::TableEdge);
    assert_eq!((placed.layer, &placed.shape), (layers[0], &note));

    let nowhere = ImportedLayout {
        drawings: vec![drawn(2, note.into())],
        ..layout
    };
    let refused = imported(&nowhere);
    assert_eq!(
        refused.unwrap_err(),
        LayoutImportError::Track(Refusal::UnknownLayer)
    );
}

#[test]
fn a_suggested_article_counts_only_after_the_user_confirmed_it() {
    let mut layout = layout(["", "", ""]);
    let named = |number| piece(number, "WL", Placement::IDENTITY).label;
    layout.pieces[0].suggestion = named("WL");
    layout.pieces[1].suggestion = named("none");
    for (suggestions, articles, names) in [
        (Suggestions::Unconfirmed, 0, [None, None, None]),
        (Suggestions::Confirmed, 1, [None, Some("none"), None]),
    ] {
        let import = LayoutImport::new(&layout, &catalogue(), suggestions).unwrap();
        assert_eq!(import.suggested(), 2);
        assert_eq!(import.project().used_articles().count(), articles);
        let pieces = import.project().track().pieces();
        let labels: Vec<_> = pieces.map(|piece| piece.imported_as.clone()).collect();
        let labels: Vec<_> = labels
            .iter()
            .map(|label| label.as_ref().map(|label| &*label.number))
            .collect();
        assert_eq!(labels, names);
    }
}

#[test]
fn a_piece_with_missing_ends_is_told_unless_its_article_has_them() {
    let mut layout = layout(["WL", "", ""]);
    let ends = layout.pieces[0].shape.ends().to_vec();
    layout.pieces[0].shape = ImportedShape::SomeEnds {
        known: vec![ends[0], ends[2]],
        missing: 1,
    };
    let ends = [(0, 1), (2, 0)].map(|(piece, end)| ImportedEnd { piece, end });
    layout.joints = vec![ImportedJoint::new(ends)];
    let problems = |layout: &ImportedLayout| imported(layout).unwrap().problems().to_vec();
    assert_eq!(problems(&layout), []);
    layout.pieces[0].label = None;
    let told = problems(&layout);
    let [problem] = told.as_slice() else {
        panic!("{told:?}");
    };
    assert_eq!(problem.kind, LayoutProblemKind::MissingEnds(1));
}
