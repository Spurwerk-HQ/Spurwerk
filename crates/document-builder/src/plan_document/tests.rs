// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests of the track plan as a document.

use std::collections::BTreeSet;

use spwk_document::api::Drawing;
use spwk_document::api::ExportFinding;
use spwk_document::api::LineKind;
use spwk_document::api::Orientation;
use spwk_document::api::PageFormat;
use spwk_document::api::Paper;
use spwk_document::api::Shape;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_shared_kernel::api::Length;
use spwk_testkit::api::sample_layers;
use spwk_testkit::api::sample_photos;
use spwk_testkit::api::sample_project;
use spwk_track::api::Alternative as Said;
use spwk_track::api::BedChange;
use spwk_track::api::Cover;
use spwk_track::api::Support;

use super::*;
use crate::note_picture::note_pictures;
use crate::plan_scale::PlanScale;
use crate::plan_scale::plan_scales;
use crate::test_project;

const STYLE: PlanStyle = PlanStyle {
    colours: PlanColours::Layers,
    notes: PlanNotes::Listed,
};

fn drawing(figure: &Figure) -> &Drawing {
    let FigureContent::Drawing(drawing) = &figure.content else {
        panic!("no drawing: {figure:?}");
    };
    drawing
}

#[test]
fn a_plan_without_visible_track_says_so() {
    let scale = Scale::new(10.0).unwrap();
    let options = PlanOptions {
        scale,
        style: STYLE,
    };
    for project in [Project::default(), test_project::hidden_circle()] {
        let document = track_plan(&project, &test_project::request(), options).unwrap();
        let empty = Block::Paragraph(MessageId::new("print-plan-empty").into());
        assert_eq!(document.blocks, [empty]);
        assert_eq!(document.scale, None);
        assert_eq!(plan_scales(&project, PageFormat::default(), STYLE), []);
    }
}

#[test]
fn a_plan_is_drawn_only_on_paper_that_holds_it() {
    let curve = Curve::straight(Pose::default(), Length::from_millimetres(1e6)).unwrap();
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let curves = vec![curve];
    editor
        .execute(Command::PlaceFree { curves, layer })
        .unwrap();
    let options = PlanOptions {
        scale: Scale::FULL_SIZE,
        style: STYLE,
    };
    let document = track_plan(editor.project(), &test_project::request(), options);
    assert_eq!(document, None);
}

#[test]
fn every_offered_scale_keeps_the_figure_on_its_page() {
    for project in [sample_project(), sample_layers()] {
        for paper in Paper::ALL {
            for orientation in [Orientation::Portrait, Orientation::Landscape] {
                let page = PageFormat { paper, orientation };
                let scales = plan_scales(&project, page, STYLE);
                assert!(!scales.is_empty(), "{page:?}");
                for PlanScale { scale, pages } in scales {
                    let mut request = test_project::request();
                    request.page = page;
                    let options = PlanOptions {
                        scale,
                        style: STYLE,
                    };
                    let document = track_plan(&project, &request, options).unwrap();
                    assert_eq!(document.check(), []);
                    let figures = document.figures().count();
                    assert_eq!(figures, pages);
                    let [Block::Figure(figure), Block::Legend(legend), ..] =
                        document.blocks.as_slice()
                    else {
                        panic!("another order: {:?}", document.blocks);
                    };
                    let drawing = drawing(figure);
                    let size = drawing.size;
                    assert!(
                        size.cmple(page.figure_size(page.legend_rows(legend).len()))
                            .all(),
                        "{size}"
                    );
                    test_project::assert_inside(drawing);
                }
            }
        }
    }
}

#[test]
fn a_larger_paper_shows_a_larger_plan() {
    let project = sample_project();
    let largest = |paper| {
        let page = PageFormat {
            paper,
            orientation: Orientation::Landscape,
        };
        let scales = plan_scales(&project, page, STYLE);
        let whole = scales.iter().find(|scale| scale.pages == 1);
        whole.unwrap().scale.ratio()
    };
    assert!(largest(Paper::A1) < largest(Paper::A4));
}

#[test]
fn layers_have_their_colours_unless_the_printer_has_none() {
    let project = sample_project();
    let scale = Scale::new(20.0).unwrap();
    for (colours, expected) in [(PlanColours::Layers, true), (PlanColours::Black, false)] {
        let style = PlanStyle { colours, ..STYLE };
        let options = PlanOptions { scale, style };
        let document = track_plan(&project, &test_project::request(), options).unwrap();
        let figure = document.figures().next().unwrap();
        let has_colour = drawing(figure).shapes.iter().any(|shape| match shape {
            Shape::Stroke(stroke) => matches!(stroke.ink, Ink::Layer(_)),
            Shape::Label(_) | Shape::Area(_) | Shape::Cutout(_) => false,
        });
        assert_eq!(has_colour, expected);
        let Some(Block::Legend(legend)) = document.blocks.get(1) else {
            panic!("no legend");
        };
        let names = |entry: &&spwk_document::api::LegendEntry| {
            entry.meaning == Text::Plain("Station".to_owned())
        };
        assert_eq!(legend.iter().filter(names).count(), 1);
    }
}

#[test]
fn hidden_track_is_dashed_and_a_bridge_has_edges() {
    let curve = Curve::straight(Pose::default(), Length::from_millimetres(500.0)).unwrap();
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let curves = vec![curve];
    let placed = editor.execute(Command::PlaceFree { curves, layer });
    let pieces: BTreeSet<_> = placed.unwrap().new_objects().collect();
    let options = PlanOptions {
        scale: Scale::new(10.0).unwrap(),
        style: STYLE,
    };
    let drawn = |editor: &Editor| {
        let document = track_plan(editor.project(), &test_project::request(), options).unwrap();
        let shapes = &drawing(document.figures().next().unwrap()).shapes;
        let dashed = shapes.iter().filter(
            |shape| matches!(shape, Shape::Stroke(stroke) if stroke.kind == LineKind::Dashed),
        );
        let Some(Block::Legend(legend)) = document.blocks.get(1) else {
            panic!("no legend");
        };
        let has = |id| legend.iter().any(|entry| entry.meaning == Text::from(id));
        let [hidden, bridge] = [
            MessageId::new("print-legend-hidden-track"),
            MessageId::new("print-legend-bridge"),
        ]
        .map(has);
        (shapes.len(), dashed.count(), hidden, bridge)
    };
    let (plain, dashed, ..) = drawn(&editor);
    assert_eq!(drawn(&editor), (plain, dashed, false, false));
    for (change, expected) in [
        (
            BedChange::Cover(Cover::Hidden),
            (plain, dashed + 1, true, false),
        ),
        (
            BedChange::Support(Support::Bridge),
            (plain + 2, dashed + 1, true, true),
        ),
    ] {
        let pieces = pieces.clone();
        editor
            .execute(Command::ChangeBed { pieces, change })
            .unwrap();
        assert_eq!(drawn(&editor), expected);
    }
}

#[test]
fn notes_are_listed_by_their_numbers_or_left_out() {
    let project = sample_project();
    let scale = Scale::new(10.0).unwrap();
    let plan = |notes| {
        let style = PlanStyle { notes, ..STYLE };
        let options = PlanOptions { scale, style };
        track_plan(&project, &test_project::request(), options).unwrap()
    };
    let listed = plan(PlanNotes::Listed);
    let Some(Block::Section(section)) = listed.blocks.last() else {
        panic!("no notes: {:?}", listed.blocks);
    };
    let [Block::List(list)] = section.blocks.as_slice() else {
        panic!("no list: {section:?}");
    };
    assert_eq!(list.kind, ListKind::Numbered);
    assert_eq!(
        list.items.first(),
        Some(&Text::Plain("Buy a signal".to_owned()))
    );
    let link = Argument::Text("https://spurwerk.example/plan".to_owned());
    let has_link = |text: &Text| matches!(text, Text::Message(_, values) if values.contains(&("link", link.clone())));
    assert!(list.items.last().is_some_and(has_link));
    let count = |document: &Document| {
        let figure = document.figures().next().unwrap();
        drawing(figure).shapes.len()
    };
    let left_out = plan(PlanNotes::LeftOut);
    assert_eq!(left_out.blocks.len(), 2);
    // Two strokes and a number for each note.
    assert_eq!(count(&listed) - count(&left_out), list.items.len() * 3);
}

#[test]
fn someone_who_does_not_see_the_plan_hears_its_words() {
    let project = sample_project();
    let scale = Scale::new(10.0).unwrap();
    let options = PlanOptions {
        scale,
        style: STYLE,
    };
    let document = track_plan(&project, &test_project::request(), options).unwrap();
    let figure = document.figures().next().unwrap();
    let Alternative::Text(Text::Message(_, values)) = &figure.alternative else {
        panic!("no message: {:?}", figure.alternative);
    };
    let texts = Argument::Text("Siding for two wagons".to_owned());
    assert!(values.contains(&("texts", texts)), "{values:?}");
}

#[test]
fn images_follow_the_notes_with_what_the_user_says_about_them() {
    let said = [Said::Text("A depot".to_owned()), Said::Missing];
    let project = sample_photos(said);
    let scale = Scale::new(10.0).unwrap();
    let plan = |notes| {
        let style = PlanStyle { notes, ..STYLE };
        let options = PlanOptions { scale, style };
        track_plan(&project, &test_project::request(), options).unwrap()
    };
    assert_eq!(plan(PlanNotes::Listed).figures().count(), 1);
    assert_eq!(plan(PlanNotes::LeftOut).figures().count(), 1);

    let document = plan(PlanNotes::WithPictures);
    let pictures = note_pictures(&project);
    assert_eq!(pictures.len(), 2);
    let figures: Vec<_> = document.figures().collect();
    for (picture, title) in pictures.iter().zip(["Depot", ""]) {
        let figure = figures.get(picture.image + 1).unwrap();
        let FigureContent::Picture(shown) = &figure.content else {
            panic!("no image: {figure:?}");
        };
        assert_eq!(shown.attachment.hash(), picture.file.content);
        assert_eq!(figure.caption, Some(picture.caption()));
        assert_eq!(picture.file.title, title);
        assert_eq!(picture.number, 1);
    }
    let expected = Text::Plain("A depot".to_owned());
    assert_eq!(figures[1].alternative, Alternative::Text(expected));
    assert_eq!(document.check(), [ExportFinding::NoAlternative(2)]);
}
