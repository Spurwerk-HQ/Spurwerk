// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests of plans on several sheets, of their marks and of their legend.

use spwk_document::api::Document;
use spwk_document::api::LegendEntry;
use spwk_document::api::LegendWidth;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::sample_layers;
use spwk_testkit::api::sample_project;
use spwk_track::api::DrawingShape;
use spwk_track::api::Group;

use super::*;
use crate::plan_document::PlanNotes;
use crate::plan_document::PlanStyle;
use crate::plan_document::track_plan;
use crate::plan_scale::plan_scales;
use crate::test_project;
use crate::tiling::Tiling;

const LENGTH: Length = Length::from_millimetres(100.0);

fn plan(project: &Project, ratio: f64) -> Document {
    let options = PlanOptions {
        scale: Scale::new(ratio).unwrap(),
        style: PlanStyle::default(),
    };
    track_plan(project, &test_project::request(), options).unwrap()
}

fn drawings(document: &Document) -> Vec<&Drawing> {
    let figures = document
        .figures()
        .filter_map(|figure| match &figure.content {
            FigureContent::Drawing(drawing) => Some(drawing),
            FigureContent::Picture(_) => None,
        });
    figures.collect()
}

/// The words in `shapes`, also in what is cut out.
fn words(shapes: &[Shape]) -> Vec<&str> {
    let mut found = Vec::new();
    for shape in shapes {
        match shape {
            Shape::Label(label) => {
                if let Text::Plain(text) = &label.text {
                    found.push(text.as_str());
                }
            }
            Shape::Cutout(cutout) => found.extend(words(&cutout.shapes)),
            Shape::Stroke(_) | Shape::Area(_) => {}
        }
    }
    found
}

fn legend(document: &Document) -> &[LegendEntry] {
    let legend = document.blocks.iter().find_map(|block| match block {
        Block::Legend(entries) => Some(entries.as_slice()),
        Block::Section(_)
        | Block::Paragraph(_)
        | Block::List(_)
        | Block::Table(_)
        | Block::Figure(_) => None,
    });
    legend.unwrap()
}

/// Every text of the user's is drawn on the overview and on at least one part.
#[test]
fn an_overview_leads_to_the_parts() {
    let project = sample_project();
    let document = plan(&project, 2.0);
    let scales = plan_scales(&project, document.page, PlanStyle::default());
    let parts = scales.iter().find(|one| Some(one.scale) == document.scale);
    let parts = parts.unwrap().pages - 1;
    let drawings = drawings(&document);
    let (overview, sheets) = drawings.split_first().unwrap();
    assert!(parts > 4 && sheets.len() == parts, "{parts} parts");
    let on_overview = words(&overview.shapes);
    for number in 1..=parts {
        assert!(
            on_overview.contains(&number.to_string().as_str()),
            "{number}"
        );
    }
    for drawing in &drawings {
        test_project::assert_inside(drawing);
    }
    let on_sheets: Vec<_> = sheets
        .iter()
        .flat_map(|sheet| words(&sheet.shapes))
        .collect();
    for text in ["G1", "Siding for", "two wagons"] {
        assert!(
            on_overview.contains(&text) && on_sheets.contains(&text),
            "{text}"
        );
    }
}

/// The crosses of two neighbours lie on the same point of the layout.
#[test]
fn neighbours_are_glued_mark_on_mark() {
    let size = DVec2::new(170.0, 220.0);
    let bounds = Bounds::around([DVec2::ZERO, DVec2::new(500.0, 400.0)]).unwrap();
    let tiling = Tiling::new(bounds, size, Scale::FULL_SIZE).unwrap();
    let project = sample_project();
    let shown = ShownPlan::of(&project, PlanNotes::Listed).unwrap();
    let tiles = tiling.tiles(&shown, Scale::FULL_SIZE);
    let crosses = |tile: &Tile, way| {
        let corner = tile.area.least().with_y(tile.area.greatest().y);
        let marks = alignment_marks(size, way, 1).into_iter();
        let starts = marks.filter_map(move |shape| match shape {
            Shape::Stroke(stroke) => {
                let on_part = stroke.path.start - DVec2::splat(EDGE);
                Some(corner + DVec2::new(on_part.x, -on_part.y))
            }
            Shape::Label(_) | Shape::Area(_) | Shape::Cutout(_) => None,
        });
        starts.collect::<Vec<_>>()
    };
    let mut pairs = 0;
    for tile in &tiles {
        for (way, number) in neighbours(tile, &tiles) {
            let other = tiles.iter().find(|other| other.number == number).unwrap();
            let pair = crosses(tile, way).into_iter().zip(crosses(other, -way));
            for (one, other) in pair {
                assert!(one.distance(other) < 1e-9, "{one} and {other}");
                pairs += 1;
            }
        }
    }
    assert!(pairs > 0);
}

#[test]
fn a_part_without_track_is_left_out() {
    let mut editor = Editor::new(sample_layers());
    let far = Curve::straight(Pose::new(DVec2::splat(-1_000.0), Angle::ZERO), LENGTH).unwrap();
    let place = Command::PlaceFree {
        curves: vec![far],
        layer: ObjectId::FIRST,
    };
    editor.execute(place).unwrap();
    let document = plan(editor.project(), 1.0);
    let parts = drawings(&document).len() - 1;
    // The sheets between the two ends of the plan show nothing.
    assert!((4..10).contains(&parts), "{parts}");
}

/// The parts of a piece of track and of a group are only on the sheets that they reach.
#[test]
fn a_part_holds_only_what_reaches_it() {
    const COUNT: u32 = 200;
    let mut editor = Editor::new(Project::default());
    let layer = ObjectId::FIRST;
    let ends = |rank: u32, y: f64| [rank, rank + 1].map(|x| DVec2::new(f64::from(x) * 10.0, y));
    let curves = (0..COUNT).map(|rank| {
        let [from, to] = ends(rank, 0.0);
        Curve::between(from, to).unwrap()
    });
    let curves: Vec<_> = curves.collect();
    let first = Command::PlaceFree {
        curves: curves.iter().take(1).copied().collect(),
        layer,
    };
    editor.execute(first).unwrap();
    let piece = editor.project().track().pieces().next().unwrap().id;
    editor.execute(Command::Reshape { piece, curves }).unwrap();
    let figures = (0..COUNT).map(|rank| DrawingShape::Line(ends(rank, 50.0)).into());
    let shape = DrawingShape::Group(Group {
        figures: figures.collect(),
        imported_as: None,
    });
    editor.execute(Command::Annotate { shape, layer }).unwrap();
    let document = plan(editor.project(), 1.0);
    let drawings = drawings(&document);
    let (_, sheets) = drawings.split_first().unwrap();
    assert!(sheets.len() > 8, "{}", sheets.len());
    let seen = sheets.iter().flat_map(|sheet| &sheet.shapes);
    let seen = seen.filter_map(|shape| match shape {
        Shape::Cutout(cutout) => Some(&cutout.shapes),
        Shape::Stroke(_) | Shape::Area(_) | Shape::Label(_) => None,
    });
    let strokes = seen.flatten().filter(|shape| match shape {
        Shape::Stroke(stroke) => stroke.ink != Ink::Grid,
        Shape::Area(_) | Shape::Label(_) | Shape::Cutout(_) => false,
    });
    let count = u32::try_from(strokes.count()).unwrap();
    assert!((2 * COUNT..3 * COUNT).contains(&count), "{count}");
}

#[test]
fn a_plan_has_room_for_so_many_lines() {
    let project = sample_project();
    let shown = ShownPlan::of(&project, PlanNotes::Listed).unwrap();
    let options = PlanOptions {
        scale: Scale::new(10.0).unwrap(),
        style: PlanStyle::default(),
    };
    let page = test_project::request().page;
    let draw = |room: &mut Room| plan_drawing::draw(&project, &shown, page, options, room).is_ok();
    let mut room = Room::for_plan();
    assert!(draw(&mut room));
    let needed = Room::for_plan().left() - room.left();
    assert!(draw(&mut Room::of(needed)));
    assert!(!draw(&mut Room::of(needed - 1)));
}
#[test]
fn layers_are_told_apart_without_colour() {
    let document = plan(&sample_layers(), 10.0);
    let drawing = drawings(&document);
    let numbers = words(&drawing.first().unwrap().shapes);
    let entries = legend(&document);
    for (name, number) in [("Station", "1"), ("Yard", "2")] {
        assert!(numbers.contains(&number), "{numbers:?}");
        let named = |entry: &&LegendEntry| entry.meaning == Text::Plain(name.to_owned());
        let entry = entries.iter().find(named).unwrap();
        assert_eq!(words(&entry.sample.shapes), [number]);
    }
    // A single layer needs no number.
    let alone = plan(&sample_project(), 10.0);
    let layer = legend(&alone).first().unwrap();
    assert_eq!(words(&layer.sample.shapes), [""; 0]);
}

#[test]
fn articles_of_other_tools_name_their_origin() {
    let document = plan(&sample_layers(), 5.0);
    let drawing = drawings(&document);
    let numbers = words(&drawing.first().unwrap().shapes);
    let count = |text: &str| numbers.iter().filter(|word| **word == text).count();
    // The second stands beside the placeholder.
    assert_eq!(count("G2 (A)"), 2);
    assert_eq!(count("G1"), 2);
    let origin = legend(&document).last().unwrap();
    assert_eq!(words(&origin.sample.shapes), ["(A)"]);
    assert_eq!(origin.width, LegendWidth::Row);
    let Text::Message(id, _) = &origin.meaning else {
        panic!("{origin:?}");
    };
    assert_eq!(id.as_str(), "part-of-third-party");
}

#[test]
fn a_missing_article_has_a_placeholder() {
    let document = plan(&sample_layers(), 5.0);
    let missing = MessageId::new("print-legend-placeholder");
    let is_missing = |entry: &LegendEntry| entry.meaning == missing.into();
    assert!(legend(&document).iter().any(is_missing));
    let figure = document.figures().next().unwrap();
    let Alternative::Text(Text::Message(_, values)) = &figure.alternative else {
        panic!("{:?}", figure.alternative);
    };
    assert!(values.contains(&("count", Argument::Count(4))));
}
