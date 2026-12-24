// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The track plan to scale (R-IO-5, R-IO-12).

use spwk_document::api::Alternative;
use spwk_document::api::Argument;
use spwk_document::api::Block;
use spwk_document::api::Document;
use spwk_document::api::Figure;
use spwk_document::api::Ink;
use spwk_document::api::List;
use spwk_document::api::ListKind;
use spwk_document::api::Section;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Layer;
use spwk_track::api::Note;

use crate::plan_drawing;
use crate::request::DocumentRequest;
use crate::shown_plan::ShownPlan;

/// How a plan is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanOptions {
    /// The scale of the plan.
    pub scale: Scale,
    /// What it shows and how.
    pub style: PlanStyle,
}

/// What a plan shows and how, whatever its scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlanStyle {
    /// Whether layers have their colours.
    pub colours: PlanColours,
    /// Whether the notes are listed.
    pub notes: PlanNotes,
}

/// Whether a plan has the notes of the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlanNotes {
    /// Each has a number on the plan and its text in a list below, which may need more pages.
    #[default]
    Listed,
    /// None, for a file that holds one page.
    LeftOut,
}

/// Whether the track of a layer has the colour that the user gave it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlanColours {
    /// Each layer in its colour.
    #[default]
    Layers,
    /// All in black, for a printer without colour.
    Black,
}

impl PlanColours {
    pub(crate) fn ink(self, layer: &Layer) -> Ink {
        match (self, layer.colour) {
            (Self::Layers, Some(colour)) => Ink::Layer(colour.0),
            (Self::Layers, None) | (Self::Black, _) => Ink::Primary,
        }
    }
}

/// The visible track and drawing objects of `project` to scale, with their dimensions, a grid, a
/// legend and the notes.
#[must_use]
pub fn track_plan(project: &Project, request: &DocumentRequest, options: PlanOptions) -> Document {
    let kind = MessageId::new("print-track-plan").into();
    let Some(shown) = ShownPlan::of(project, options.style.notes) else {
        let empty = Block::Paragraph(MessageId::new("print-plan-empty").into());
        return request.document(project, kind, None, vec![empty]);
    };
    let figure = Figure {
        drawing: plan_drawing::draw(project, &shown, request.page, options),
        alternative: Alternative::Text(alternative(&shown, options.scale)),
    };
    let legend = shown.legend(project, options);
    let mut blocks = vec![Block::Figure(figure), Block::Legend(legend)];
    if !shown.notes.is_empty() {
        blocks.push(Block::Section(Section {
            heading: MessageId::new("print-notes").into(),
            blocks: vec![Block::List(List {
                kind: ListKind::Numbered,
                items: shown.notes.iter().map(|note| note_text(note)).collect(),
            })],
        }));
    }
    request.document(project, kind, Some(options.scale), blocks)
}

/// What stands for the drawing, with the words that are written on it.
fn alternative(shown: &ShownPlan<'_>, scale: Scale) -> Text {
    let size = shown.bounds(scale).size();
    let mut arguments = vec![
        ("count", Argument::Count(shown.pieces.len())),
        ("width", length(size.x)),
        ("height", length(size.y)),
    ];
    let words = shown.words();
    if words.is_empty() {
        return Text::Message(MessageId::new("print-plan-alternative"), arguments);
    }
    arguments.push(("texts", Argument::Text(words.join("; "))));
    Text::Message(
        MessageId::new("print-plan-alternative-with-texts"),
        arguments,
    )
}

fn note_text(note: &Note) -> Text {
    let Some(link) = &note.link else {
        return Text::Plain(note.text.clone());
    };
    if note.text.trim().is_empty() {
        return Text::Plain(link.as_str().to_owned());
    }
    let arguments = vec![
        ("text", Argument::Text(note.text.clone())),
        ("link", Argument::Text(link.as_str().to_owned())),
    ];
    Text::Message(MessageId::new("print-note-with-link"), arguments)
}
const fn length(millimetres: f64) -> Argument {
    Argument::Length(Length::from_millimetres(millimetres))
}

#[cfg(test)]
mod tests {
    use spwk_document::api::Orientation;
    use spwk_document::api::PageFormat;
    use spwk_document::api::Paper;
    use spwk_document::api::Shape;

    use spwk_testkit::api::sample_project;

    use super::*;
    use crate::plan_scale::plan_scales;
    use crate::test_project;

    const STYLE: PlanStyle = PlanStyle {
        colours: PlanColours::Layers,
        notes: PlanNotes::Listed,
    };

    #[test]
    fn a_plan_without_visible_track_says_so() {
        let scale = Scale::new(10.0).unwrap();
        let options = PlanOptions {
            scale,
            style: STYLE,
        };
        for project in [Project::default(), test_project::hidden_circle()] {
            let document = track_plan(&project, &test_project::request(), options);
            let empty = Block::Paragraph(MessageId::new("print-plan-empty").into());
            assert_eq!(document.blocks, [empty]);
            assert_eq!(document.scale, None);
            assert_eq!(plan_scales(&project, PageFormat::default(), STYLE), []);
        }
    }

    #[test]
    fn every_offered_scale_keeps_the_figure_on_its_page() {
        let project = sample_project();
        for paper in Paper::ALL {
            for orientation in [Orientation::Portrait, Orientation::Landscape] {
                let page = PageFormat { paper, orientation };
                let scales = plan_scales(&project, page, STYLE);
                assert!(!scales.is_empty(), "{page:?}");
                for scale in scales {
                    let mut request = test_project::request();
                    request.page = page;
                    let options = PlanOptions {
                        scale,
                        style: STYLE,
                    };
                    let document = track_plan(&project, &request, options);
                    assert_eq!(document.check(), []);
                    let [Block::Figure(figure), Block::Legend(legend), ..] =
                        document.blocks.as_slice()
                    else {
                        panic!("another order: {:?}", document.blocks);
                    };
                    let size = figure.drawing.size;
                    assert!(size.cmple(page.figure_size(legend.len())).all(), "{size}");
                    test_project::assert_inside(&figure.drawing);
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
            scales.first().unwrap().ratio()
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
            let document = track_plan(&project, &test_project::request(), options);
            let figure = document.figures().next().unwrap();
            let has_colour = figure.drawing.shapes.iter().any(|shape| match shape {
                Shape::Stroke(stroke) => matches!(stroke.ink, Ink::Layer(_)),
                Shape::Label(_) => false,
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
    fn notes_are_listed_by_their_numbers_or_left_out() {
        let project = sample_project();
        let scale = Scale::new(10.0).unwrap();
        let plan = |notes| {
            let style = PlanStyle { notes, ..STYLE };
            let options = PlanOptions { scale, style };
            track_plan(&project, &test_project::request(), options)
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
            figure.drawing.shapes.len()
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
        let document = track_plan(&project, &test_project::request(), options);
        let figure = document.figures().next().unwrap();
        let Alternative::Text(Text::Message(_, values)) = &figure.alternative else {
            panic!("no message: {:?}", figure.alternative);
        };
        let texts = Argument::Text("Siding for two wagons".to_owned());
        assert!(values.contains(&("texts", texts)), "{values:?}");
    }
}
