// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Projects that use everything the format can hold. Their articles are invented.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::DataSource;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Evidence;
use spwk_catalogue::api::EvidenceStatus;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::SourceKind;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curvature;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_project::api::ArticleReference;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_shared_kernel::api::WebAddress;
use spwk_track::api::Anchor;
use spwk_track::api::AnchorPlace;
use spwk_track::api::Colour;
use spwk_track::api::Connection;
use spwk_track::api::Cover;
use spwk_track::api::Dimension;
use spwk_track::api::DrawingLook;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::EndpointRef;
use spwk_track::api::Frame;
use spwk_track::api::Group;
use spwk_track::api::ImportedAs;
use spwk_track::api::Insulation;
use spwk_track::api::Label;
use spwk_track::api::Laid;
use spwk_track::api::Layer;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;
use spwk_track::api::Marker;
use spwk_track::api::NewDrawing;
use spwk_track::api::Note;
use spwk_track::api::NoteFile;
use spwk_track::api::Piece;
use spwk_track::api::Profile;
use spwk_track::api::Purpose;
use spwk_track::api::Sleepers;
use spwk_track::api::Source;
use spwk_track::api::Support;
use spwk_track::api::Timber;
use spwk_track::api::Tolerance;
use spwk_track::api::TrackBed;
use spwk_track::api::TrackPlan;

const LENGTH: f64 = 119.5;

/// The Projects by name, the smallest first.
pub(crate) fn all() -> [(&'static str, Project); 2] {
    [
        ("empty", Project::default()),
        ("small-layout", small_layout()),
    ]
}

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

fn number(number: &str, status: NumberStatus) -> ArticleNumber {
    ArticleNumber {
        brand: "Example".to_owned(),
        number: number.to_owned(),
        status,
    }
}

fn id(number: u8) -> ArticleId {
    ArticleId::from_random([number; 16])
}

fn article(number: ArticleNumber, id: ArticleId, origin: Origin, measures: Measures) -> ArticleUse {
    let sources = match origin {
        Origin::Bundled { .. } => vec![Arc::new(DataSource {
            key: OVERVIEW.to_owned(),
            kind: SourceKind::RangeOverview,
            title: "Example catalogue 2026, page 12".to_owned(),
            edition: Some("2026".to_owned()),
            address: None,
        })],
        Origin::Own | Origin::ThirdParty(_) => Vec::new(),
    };
    let names = [("de", "Beispielgleis"), ("en", "Example track")];
    ArticleUse::Embedded(Arc::new(Article {
        id,
        numbers: vec![number],
        names: names
            .map(|(language, name)| (language.to_owned(), name.to_owned()))
            .into_iter()
            .collect::<BTreeMap<_, _>>(),
        origin,
        replaced_by: None,
        sources,
        track: TrackArticle::derived(Scale::new(87.0).unwrap(), mm(16.5), measures).unwrap(),
    }))
}

/// The key of a source.
const OVERVIEW: &str = "overview";

fn articles() -> Vec<ArticleUse> {
    let evidence = Evidence {
        source: OVERVIEW.to_owned(),
        checked: "2026-12-01".to_owned(),
        status: EvidenceStatus::Provisional,
    };
    let straight = Measures::Straight {
        length: Value::Known {
            value: mm(LENGTH),
            tolerance: Some(mm(0.2)),
            evidence: Some(evidence),
        },
    };
    let turnout = Measures::Turnout {
        length: Value::plain(mm(230.0)),
        lead: Value::plain(mm(10.0)),
        radius: Value::plain(mm(900.0)),
        angle: Value::plain(Angle::from_degrees(12.0)),
        side: Side::Right,
    };
    let licence = "CC0-1.0".to_owned();
    vec![
        article(
            number("G119", NumberStatus::Current),
            id(1),
            Origin::Bundled { licence },
            straight,
        ),
        article(
            number("WR15", NumberStatus::Former),
            id(2),
            Origin::Own,
            turnout,
        ),
        ArticleUse::Referenced(ArticleReference {
            id: id(3),
            number: Some(number("F940", NumberStatus::Current)),
            source: ThirdPartySource {
                tool: "Example tool".to_owned(),
                collection: "Example H0".to_owned(),
                licence: Some("GPL-2.0-only".to_owned()),
                version: "0".repeat(64),
            },
        }),
        ArticleUse::Lost(id(4)),
    ]
}

fn shape(articles: &[ArticleUse], article: ArticleId) -> Option<Arc<TrackGeometry>> {
    articles.iter().find_map(|found| match found {
        ArticleUse::Embedded(found) if found.id == article => {
            Some(Arc::new(found.track.geometry.clone()))
        }
        ArticleUse::Embedded(_) | ArticleUse::Referenced(_) | ArticleUse::Lost(_) => None,
    })
}

fn free(curve: Curve) -> Arc<TrackGeometry> {
    Arc::new(TrackGeometry::of_curve(curve))
}

fn layers(ground: ObjectId, hidden: ObjectId) -> Vec<Layer> {
    vec![
        Layer {
            id: ground,
            name: "Ground level".to_owned(),
            is_visible: true,
            is_locked: false,
            is_module: true,
            colour: Some(Colour([0, 90, 181])),
        },
        Layer {
            id: hidden,
            name: "Hidden yard".to_owned(),
            is_visible: false,
            is_locked: true,
            is_module: false,
            colour: None,
        },
    ]
}

/// The file that belongs to the note.
pub(crate) fn attachment() -> Attachment {
    Attachment::new("Ausfahrsignal Süd".as_bytes(), "txt").unwrap()
}

fn drawings([ground, hidden]: [ObjectId; 2], piece: ObjectId) -> Vec<DrawingObject> {
    let anchor = |place| Anchor { piece, place };
    let at = |x: f64, y: f64| DVec2::new(x, y);
    let ends = [at(0.0, -20.0), at(2.0 * LENGTH, -20.0)];
    let frame = |x: f64, width: f64, height: f64| Frame {
        centre: Pose::new(at(x, 500.0), Angle::from_degrees(15.0)),
        width: mm(width),
        height: mm(height),
    };
    let shapes = [
        DrawingShape::Line(ends),
        DrawingShape::Dimension(Dimension {
            ends,
            anchors: [
                Some(anchor(AnchorPlace::End(EndpointIndex(0)))),
                Some(anchor(AnchorPlace::Within(at(2.0 * LENGTH, -20.0)))),
            ],
            offset: mm(-25.0),
            text_size: mm(8.0),
        }),
        DrawingShape::Rectangle(frame(0.0, 300.0, 120.0)),
        DrawingShape::Ellipse(frame(400.0, 80.0, 80.0)),
        DrawingShape::Text(Label {
            start: Pose::new(at(0.0, 600.0), Angle::ZERO),
            text_size: mm(20.0),
            text: "Bahnhof\nSüd".to_owned(),
        }),
        DrawingShape::Note(Note {
            at: at(LENGTH, 0.0),
            text: "Hier fehlt noch ein Signal.".to_owned(),
            link: WebAddress::parse("https://example.org/signal"),
            files: vec![NoteFile {
                title: "Einkaufszettel".to_owned(),
                ..NoteFile::new(attachment().hash())
            }],
        }),
        platform(at(600.0, 0.0)),
        DrawingShape::Marker(Marker {
            at: at(300.0, 250.0),
            imported_as: Arc::new(ImportedAs {
                tool: "Example planner".to_owned(),
                brand: String::new(),
                number: String::new(),
                name: "943".to_owned(),
            }),
        }),
    ];
    let ids = (11..).filter_map(ObjectId::new);
    let drawings = shapes.map(NewDrawing::from).into_iter();
    let drawings = drawings.chain([shed(at(700.0, 300.0)), beam(at(0.0, -200.0))]);
    let drawings = ids.zip(drawings);
    let drawings = drawings.map(|(id, drawing)| DrawingObject::new(id, ground, drawing));
    let mut drawings: Vec<_> = drawings.collect();
    drawings[0].layer = hidden;
    drawings[0].is_locked = true;
    drawings[0].look = DrawingLook {
        width: LineWidth::Heavy,
        line: LineType::DashDot,
        ..DrawingLook::default()
    };
    drawings[2].purpose = Purpose::TableEdge;
    drawings[6].look = DrawingLook {
        colour: Some(Colour([176, 176, 160])),
        width: LineWidth::Real(mm(3.0)),
        line: LineType::Solid,
        is_filled: true,
    };
    drawings
}

/// The outline of a building with its name.
fn shed(corner: DVec2) -> NewDrawing {
    let walls = Frame::between(corner, corner + DVec2::new(90.0, 60.0));
    let sign = Label {
        start: Pose::new(corner + DVec2::splat(5.0), Angle::ZERO),
        text_size: mm(12.0),
        text: "Lokschuppen".to_owned(),
    };
    let walls = NewDrawing {
        look: DrawingLook {
            colour: Some(Colour([160, 60, 40])),
            is_filled: true,
            ..DrawingLook::default()
        },
        ..DrawingShape::Rectangle(walls).into()
    };
    let group = Group {
        figures: vec![walls, DrawingShape::Text(sign).into()],
        imported_as: Some(Arc::new(ImportedAs {
            tool: "Example planner".to_owned(),
            brand: "Example".to_owned(),
            number: "S-1".to_owned(),
            name: "Shed".to_owned(),
        })),
    };
    NewDrawing {
        purpose: Purpose::Building,
        ..DrawingShape::Group(group).into()
    }
}

/// A piece of benchwork.
fn beam(start: DVec2) -> NewDrawing {
    let timber = Timber {
        profile: Profile::LGirder,
        width: mm(20.0),
        height: mm(80.0),
        laid: Laid::OnEdge,
    };
    NewDrawing {
        purpose: Purpose::Benchwork(Some(timber)),
        ..DrawingShape::Line([start, start + DVec2::X * 1200.0]).into()
    }
}

/// An area with a round end.
fn platform(corner: DVec2) -> DrawingShape {
    let [width, length] = [40.0, 200.0];
    let along = corner + DVec2::X * length;
    let radius = mm(width / 2.0);
    let round = Curve::arc(
        Pose::new(along, Angle::ZERO),
        radius,
        Side::Left,
        Angle::HALF_TURN,
    );
    let sides = [
        [corner, along],
        [along + DVec2::Y * width, corner + DVec2::Y * width],
        [corner + DVec2::Y * width, corner],
    ];
    let [near, far, end] = sides.map(|[from, to]| Curve::between(from, to).unwrap());
    let path = DrawingPath::new(vec![near, round.unwrap(), far, end]);
    DrawingShape::Path(path.unwrap())
}

/// What is left of an article after a cut.
fn part_of_article(layer: ObjectId) -> Piece {
    let shape = Curve::straight(Pose::default(), mm(80.0)).unwrap();
    Piece {
        id: ObjectId::new(40).unwrap(),
        source: Source::Cut(id(1)),
        geometry: Some(free(shape)),
        placement: Placement::new(DVec2::new(0.0, -100.0), Angle::ZERO),
        layer,
        is_locked: false,
        heights: BTreeMap::new(),
        bed: TrackBed::default(),
        imported_as: None,
    }
}

/// A turnout of an imported layout that has no article.
fn imported_turnout(layer: ObjectId) -> Piece {
    let straight = Curve::straight(Pose::default(), mm(160.0)).unwrap();
    let branch = Curve::arc(
        Pose::default(),
        mm(600.0),
        Side::Right,
        Angle::from_degrees(15.0),
    );
    let branch = branch.unwrap();
    let ends = vec![Pose::default().reversed(), straight.end(), branch.end()];
    let positions = [("Normal", straight), ("Reverse", branch)];
    let positions = positions.map(|(name, curve)| (name.to_owned(), vec![vec![curve]]));
    Piece {
        id: ObjectId::new(41).unwrap(),
        source: Source::Free,
        geometry: Some(Arc::new(TrackGeometry::new(ends, positions).unwrap())),
        placement: Placement::new(DVec2::new(0.0, -200.0), Angle::ZERO),
        layer,
        is_locked: false,
        heights: BTreeMap::from([(EndpointIndex(0), mm(0.0)), (EndpointIndex(2), mm(4.5))]),
        bed: TrackBed {
            cover: Cover::Hidden,
            support: Support::Bridge,
            sleepers: Sleepers::Covered,
        },
        imported_as: Some(Arc::new(ImportedAs {
            tool: "Example planner".to_owned(),
            brand: "Beispiel".to_owned(),
            number: "4711".to_owned(),
            name: "Weiche rechts".to_owned(),
        })),
    }
}

fn settings() -> ProjectSettings {
    ProjectSettings::default()
        .with_scale(Scale::new(87.0))
        .with_title("Beispielanlage „Süd“".to_owned())
        .unwrap()
        .with_gauge(Some(mm(16.5)))
        .unwrap()
        .with_minimum_radius(Some(mm(437.5)))
        .unwrap()
        .with_grid_spacing(mm(100.0))
        .unwrap()
        .with_tolerance(Tolerance {
            gap: mm(0.8),
            kink: Angle::from_degrees(1.5),
        })
        .unwrap()
}

fn small_layout() -> Project {
    let articles = articles();
    let [
        ground,
        hidden,
        one,
        two,
        turnout,
        flex,
        third_party,
        lost,
        curve,
        whole,
    ] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(|id| ObjectId::new(id).unwrap());
    let layers = layers(ground, hidden);
    let at = |x: f64, y: f64| Placement::new(DVec2::new(x, y), Angle::ZERO);
    let piece = |id, source, geometry, placement| Piece {
        id,
        source,
        geometry,
        placement,
        layer: ground,
        is_locked: false,
        heights: BTreeMap::new(),
        bed: TrackBed::default(),
        imported_as: None,
    };
    let of = |id, article, placement| {
        let geometry = shape(&articles, article);
        piece(id, Source::Article(article), geometry, placement)
    };
    let easement = Curve::clothoid(
        Pose::default(),
        mm(150.0),
        Curvature::STRAIGHT,
        Curvature::per_millimetre(1.0 / 437.5),
    )
    .unwrap();
    let handles = [[0.0, 0.0], [80.0, 0.0], [120.0, 40.0], [200.0, 40.0]].map(DVec2::from);
    let turned = Placement::new(DVec2::new(400.0, 0.0), Angle::from_degrees(30.0));
    let circle = Curve::arc(
        Pose::default(),
        mm(360.0),
        Side::Left,
        Angle::from_degrees(360.0),
    );
    let pieces = vec![
        of(one, id(1), at(0.0, 0.0)),
        of(two, id(1), at(LENGTH, 0.0)),
        of(turnout, id(2), turned.mirrored()),
        piece(
            flex,
            Source::Flex(id(1)),
            Some(free(easement)),
            at(0.0, 200.0),
        ),
        of(third_party, id(3), at(0.0, 300.0)),
        of(lost, id(4), at(0.0, 400.0)),
        Piece {
            is_locked: true,
            layer: hidden,
            ..piece(
                curve,
                Source::Free,
                Some(free(Curve::bezier(Bezier(handles)).unwrap())),
                at(0.1, 0.2),
            )
        },
        piece(
            whole,
            Source::Free,
            Some(free(circle.unwrap())),
            at(-500.0, 0.0),
        ),
        part_of_article(ground),
        imported_turnout(ground),
    ];
    let end = |piece, index| EndpointRef {
        piece,
        index: EndpointIndex(index),
    };
    let connections = vec![Connection::insulated(
        end(one, 1),
        end(two, 0),
        Insulation::Left,
    )];
    let track = TrackPlan::from_parts(layers, pieces, connections).unwrap();
    let track = track
        .with_drawings(drawings([ground, hidden], one))
        .unwrap();
    let project = Project::from_parts(settings(), articles, track).unwrap();
    project.with_attachments([attachment()])
}
