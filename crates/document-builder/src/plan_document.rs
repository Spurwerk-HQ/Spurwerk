// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The track plan to scale (R-IO-5, R-IO-12).

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_document::api::Alternative;
use spwk_document::api::Argument;
use spwk_document::api::Block;
use spwk_document::api::Document;
use spwk_document::api::Figure;
use spwk_document::api::Ink;
use spwk_document::api::Text;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Layer;
use spwk_track::api::Piece;

use crate::plan_drawing;
use crate::request::DocumentRequest;

/// How a plan is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanOptions {
    /// The scale of the plan.
    pub scale: Scale,
    /// Whether layers have their colours.
    pub colours: PlanColours,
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

/// The visible track of a Project.
#[derive(Debug)]
pub(crate) struct PlannedTrack<'a> {
    /// The pieces with the curves in their middle.
    pub(crate) pieces: Vec<(&'a Arc<Piece>, Vec<Curve>)>,
    /// The visible layers that hold a piece.
    pub(crate) layers: BTreeMap<ObjectId, &'a Layer>,
    /// The extent of all curves.
    pub(crate) bounds: Bounds,
}

impl<'a> PlannedTrack<'a> {
    /// The visible track of `project`, or `None` if there is none.
    pub(crate) fn of(project: &'a Project) -> Option<Self> {
        let plan = project.track();
        let mut layers = BTreeMap::new();
        let mut pieces = Vec::new();
        for piece in plan.pieces() {
            let layer = plan.layer(piece.layer).filter(|layer| layer.is_visible);
            let curves = piece.curves();
            if let Some(layer) = layer
                && !curves.is_empty()
            {
                layers.insert(layer.id, layer);
                pieces.push((piece, curves));
            }
        }
        let curves = pieces.iter().flat_map(|(_, curves)| curves);
        let bounds = curves.map(Curve::bounds).reduce(Bounds::union)?;
        Some(Self {
            pieces,
            layers,
            bounds,
        })
    }
}

/// The visible track of `project` to scale, with its dimensions, a grid and a legend.
#[must_use]
pub fn track_plan(project: &Project, request: &DocumentRequest, options: PlanOptions) -> Document {
    let kind = MessageId::new("print-track-plan").into();
    let Some(track) = PlannedTrack::of(project) else {
        let empty = Block::Paragraph(MessageId::new("print-plan-empty").into());
        return request.document(project, kind, None, vec![empty]);
    };
    let size = track.bounds.size();
    let arguments = vec![
        ("count", Argument::Count(track.pieces.len())),
        ("width", length(size.x)),
        ("height", length(size.y)),
    ];
    let shown = Text::Message(MessageId::new("print-plan-alternative"), arguments);
    let figure = Figure {
        drawing: plan_drawing::draw(project, &track, request.page, options),
        alternative: Alternative::Text(shown),
    };
    let legend = track.legend(project, options);
    let blocks = vec![Block::Figure(figure), Block::Legend(legend)];
    request.document(project, kind, Some(options.scale), blocks)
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

    const COLOURS: PlanColours = PlanColours::Layers;

    #[test]
    fn a_plan_without_visible_track_says_so() {
        let scale = Scale::new(10.0).unwrap();
        let options = PlanOptions {
            scale,
            colours: COLOURS,
        };
        for project in [Project::default(), test_project::hidden_circle()] {
            let document = track_plan(&project, &test_project::request(), options);
            let empty = Block::Paragraph(MessageId::new("print-plan-empty").into());
            assert_eq!(document.blocks, [empty]);
            assert_eq!(document.scale, None);
            assert_eq!(plan_scales(&project, PageFormat::default(), COLOURS), []);
        }
    }

    #[test]
    fn every_offered_scale_keeps_the_figure_on_its_page() {
        let project = sample_project();
        for paper in Paper::ALL {
            for orientation in [Orientation::Portrait, Orientation::Landscape] {
                let page = PageFormat { paper, orientation };
                let scales = plan_scales(&project, page, COLOURS);
                assert!(!scales.is_empty(), "{page:?}");
                for scale in scales {
                    let mut request = test_project::request();
                    request.page = page;
                    let options = PlanOptions {
                        scale,
                        colours: COLOURS,
                    };
                    let document = track_plan(&project, &request, options);
                    assert_eq!(document.check(), []);
                    let [Block::Figure(figure), Block::Legend(legend)] = document.blocks.as_slice()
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
            let scales = plan_scales(&project, page, COLOURS);
            scales.first().unwrap().ratio()
        };
        assert!(largest(Paper::A1) < largest(Paper::A4));
    }

    #[test]
    fn layers_have_their_colours_unless_the_printer_has_none() {
        let project = sample_project();
        let scale = Scale::new(20.0).unwrap();
        for (colours, expected) in [(COLOURS, true), (PlanColours::Black, false)] {
            let options = PlanOptions { scale, colours };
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
}
