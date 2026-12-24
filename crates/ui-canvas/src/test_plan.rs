// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Projects for the tests of the canvas.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_plan_check::api::CheckRule;
use spwk_plan_check::api::Finding;
use spwk_plan_check::api::LooseEnds;
use spwk_plan_check::api::MinimumRadius;
use spwk_plan_check::api::PlanCheck;
use spwk_project::api::ArticleReference;
use spwk_project::api::ArticleUse;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_testkit::api::sample_track_articles;
use spwk_track::api::DrawingShape;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;
use spwk_track::api::Layer;
use spwk_track::api::Piece;
use spwk_track::api::Source;
use spwk_track::api::TrackPlan;

use crate::figure::Figure;

/// The gauge of H0.
const GAUGE: Length = Length::from_millimetres(16.5);

/// The ID of the piece that was placed at this place in the order, from 0.
pub(crate) fn piece_id(project: &Project, place: usize) -> ObjectId {
    project.track().pieces().nth(place).unwrap().id
}

/// An editor of a Project in H0 with these curves as free track.
pub(crate) fn editor_with(curves: Vec<Curve>) -> Editor {
    let settings = Project::default().settings().clone();
    let settings = settings.with_gauge(Some(GAUGE)).unwrap();
    let mut editor = Editor::new(Project::default());
    editor.execute(Command::ChangeSettings(settings)).unwrap();
    let layer = editor.project().track().layers()[0].id;
    editor
        .execute(Command::PlaceFree { curves, layer })
        .unwrap();
    editor
}

/// An article of a curve to the left with a radius of 200 mm and an angle of 30 degrees.
pub(crate) fn curve_article() -> Arc<Article> {
    let measures = Measures::Curve {
        radius: Value::plain(Length::from_millimetres(200.0)),
        angle: Value::plain(Angle::from_degrees(30.0)),
    };
    article(7, "B200", measures)
}

/// A straight of 100 mm.
pub(crate) fn straight_article() -> Arc<Article> {
    let length = Value::plain(Length::from_millimetres(100.0));
    article(9, "G100", Measures::Straight { length })
}

/// Flex track of 300 mm.
pub(crate) fn flex_article() -> Arc<Article> {
    let length = Value::plain(Length::from_millimetres(300.0));
    article(10, "F300", Measures::Flex { length })
}

/// A turnout of 50 mm to the left.
pub(crate) fn turnout_article() -> Arc<Article> {
    let measures = Measures::Turnout {
        length: Value::plain(Length::from_millimetres(50.0)),
        lead: Value::plain(Length::ZERO),
        radius: Value::plain(Length::from_millimetres(200.0)),
        angle: Value::plain(Angle::from_degrees(12.0)),
        side: Side::Left,
    };
    article(8, "WL", measures)
}

fn article(key: u8, number: &str, measures: Measures) -> Arc<Article> {
    Arc::new(Article {
        id: ArticleId::from_random([key; 16]),
        numbers: vec![ArticleNumber {
            brand: "Example".to_owned(),
            number: number.to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::new(),
        origin: Origin::Own,
        replaced_by: None,
        sources: Vec::new(),
        track: TrackArticle::derived(Scale::new(87.0).unwrap(), GAUGE, measures).unwrap(),
    })
}

/// What the checks of loose ends and of the smallest radius find.
pub(crate) fn found_in(project: &Project) -> Vec<Finding> {
    let rules: Vec<Box<dyn CheckRule>> = vec![Box::new(MinimumRadius), Box::new(LooseEnds)];
    PlanCheck::new(rules).findings(project, &|| false).unwrap()
}

/// A straight with a drawing object of every kind above it.
pub(crate) fn annotated() -> Editor {
    let mut editor = editor_with(vec![straight(0.0, 0.0)]);
    let layer = editor.project().track().layers()[0].id;
    let text = |mut shape: DrawingShape, words: &str| {
        match &mut shape {
            DrawingShape::Text(label) => words.clone_into(&mut label.text),
            DrawingShape::Note(note) => words.clone_into(&mut note.text),
            DrawingShape::Line(_)
            | DrawingShape::Dimension(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_) => panic!("{shape:?} says nothing"),
        }
        shape
    };
    let at = DVec2::new;
    let shapes = [
        Figure::Line.shape(at(0.0, 60.0), at(100.0, 60.0)),
        Figure::Dimension.shape(at(0.0, 80.0), at(100.0, 80.0)),
        Figure::Rectangle.shape(at(-20.0, -30.0), at(120.0, 30.0)),
        Figure::Ellipse.shape(at(140.0, 0.0), at(220.0, 50.0)),
        text(
            Figure::Text.shape(at(140.0, 140.0), DVec2::ZERO),
            "Station\nEast",
        ),
        text(
            Figure::Note.shape(at(240.0, 80.0), DVec2::ZERO),
            "Buy a signal",
        ),
    ];
    for shape in shapes {
        editor.execute(Command::Annotate { shape, layer }).unwrap();
    }
    editor
}

/// Three straights above each other on an open, a hidden and a locked layer.
pub(crate) fn three_layers() -> Editor {
    let mut editor = editor_with(vec![straight(0.0, 0.0)]);
    for (place, y, name) in [(1, 100.0, "Hidden"), (2, 200.0, "Locked")] {
        editor.execute(Command::AddLayer(name.to_owned())).unwrap();
        let layer = editor.project().track().layers()[place].clone();
        let curves = vec![straight(0.0, y)];
        let place_free = Command::PlaceFree {
            curves,
            layer: layer.id,
        };
        editor.execute(place_free).unwrap();
        let layer = Layer {
            is_visible: name != "Hidden",
            is_locked: name == "Locked",
            ..layer
        };
        editor.execute(Command::ChangeLayer(layer)).unwrap();
    }
    editor
}

/// A straight of 100 mm to the right that begins at `start`.
pub(crate) fn straight(x: f64, y: f64) -> Curve {
    let start = DVec2::new(x, y);
    Curve::between(start, start + DVec2::new(100.0, 0.0)).unwrap()
}

/// A straight of 100 mm and a bend after it.
pub(crate) fn short_bend() -> Arc<Project> {
    let start = straight(0.0, 0.0);
    let radius = Length::from_millimetres(200.0);
    let bend = Curve::arc(start.end(), radius, Side::Left, Angle::from_degrees(30.0)).unwrap();
    Arc::new(editor_with(vec![start, bend]).project().clone())
}

/// Four straights in a line whose joints interrupt the left rail, the right one and both.
pub(crate) fn insulated_line() -> Arc<Project> {
    let mut editor = editor_with([0.0, 100.0, 200.0, 300.0].map(|x| straight(x, 0.0)).into());
    for (place, insulation) in [Insulation::Left, Insulation::Right, Insulation::Both]
        .into_iter()
        .enumerate()
    {
        let end = EndpointRef {
            piece: piece_id(editor.project(), place),
            index: EndpointIndex(1),
        };
        editor.execute(Command::Insulate(end, insulation)).unwrap();
    }
    Arc::new(editor.project().clone())
}

/// A bend below the minimum radius between a gap and a free end.
pub(crate) fn faulty() -> Arc<Project> {
    let start = straight(0.0, 0.0);
    let after_gap = Pose::new(DVec2::new(104.0, 0.0), Angle::ZERO);
    let radius = Length::from_millimetres(200.0);
    let bend = Curve::arc(after_gap, radius, Side::Left, Angle::from_degrees(40.0)).unwrap();
    let mut editor = editor_with(vec![start, bend]);
    let settings = editor.project().settings().clone();
    let minimum = Some(Length::from_millimetres(360.0));
    let settings = settings.with_minimum_radius(minimum).unwrap();
    editor.execute(Command::ChangeSettings(settings)).unwrap();
    Arc::new(editor.project().clone())
}

/// An oval of two straights and four quarter circles.
pub(crate) fn oval() -> Arc<Project> {
    let straight = |at| Curve::straight(at, Length::from_millimetres(300.0)).unwrap();
    let quarter = |at| {
        let radius = Length::from_millimetres(200.0);
        Curve::arc(at, radius, Side::Left, Angle::from_degrees(90.0)).unwrap()
    };
    let mut at = Pose::new(DVec2::ZERO, Angle::ZERO);
    let mut curves = Vec::new();
    for _ in 0..2 {
        for piece in [&straight as &dyn Fn(Pose) -> Curve, &quarter, &quarter] {
            let curve = piece(at);
            at = curve.end();
            curves.push(curve);
        }
    }
    Arc::new(editor_with(curves).project().clone())
}

/// One piece of every kind of track article, in rows of four with the flex track at the end.
pub(crate) fn every_kind() -> Arc<Project> {
    const COLUMN: f64 = 450.0;
    const ROW: f64 = -280.0;
    let mut editor = editor_with(Vec::new());
    let layer = editor.project().track().layers()[0].id;
    let places = (0..3).flat_map(|row| (0..4).map(move |column| (column, row)));
    let mut articles = sample_track_articles();
    articles.sort_by_key(|article| matches!(article.track.measures, Measures::Flex { .. }));
    for (article, (column, row)) in articles.into_iter().zip(places) {
        let at = DVec2::new(COLUMN * f64::from(column), ROW * f64::from(row));
        let place = Command::PlaceArticle {
            article: Arc::new(article),
            placement: Placement::new(at, Angle::ZERO),
            layer,
        };
        editor.execute(place).unwrap();
    }
    Arc::new(editor.project().clone())
}

/// Three straights of 100 mm in a line; the article of the middle one is missing.
pub(crate) fn with_placeholder() -> Project {
    let editor = editor_with(
        (0..3)
            .map(|place| straight(100.0 * f64::from(place), 0.0))
            .collect(),
    );
    let project = editor.project();
    let article = straight_article();
    let missing = piece_id(project, 1);
    let pieces = project.track().pieces().map(|piece| {
        let mut piece = Piece::clone(piece);
        if piece.id == missing {
            piece.placement = Placement::new(piece.start().position, Angle::ZERO);
            piece.source = Source::Article(article.id);
            piece.geometry = None;
        }
        piece
    });
    let layers = project.track().layers().to_vec();
    let connections: Vec<_> = project.track().connections().collect();
    let track = TrackPlan::from_parts(layers, pieces, connections).unwrap();
    let reference = ArticleReference {
        id: article.id,
        number: article.numbers.first().cloned(),
        source: ThirdPartySource {
            tool: "Example tool".to_owned(),
            collection: "Example H0".to_owned(),
            licence: None,
            version: "1".to_owned(),
        },
    };
    let articles = vec![ArticleUse::Referenced(reference)];
    Project::from_parts(project.settings().clone(), articles, track).unwrap()
}
