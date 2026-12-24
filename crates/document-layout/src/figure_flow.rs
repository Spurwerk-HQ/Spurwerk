// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Figures: drawings and the user's images.

use glam::DVec2;
use spwk_document::api::Alternative;
use spwk_document::api::Anchor;
use spwk_document::api::Drawing;
use spwk_document::api::Figure;
use spwk_document::api::FigureContent;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document::api::Shape;
use spwk_theme::api::PrintText;

use crate::element::Role;
use crate::flow::Flow;
use crate::flow::TOLERANCE;
use crate::font;
use crate::layout;
use crate::layout::Artifact;
use crate::layout::LayoutError;
use crate::layout::Line;
use crate::layout::Mark;
use crate::layout::Owner;
use crate::layout::PlacedPicture;
use crate::layout::TextRun;

impl Flow<'_> {
    pub(crate) fn figure(&mut self, figure: &Figure) -> Result<(), LayoutError> {
        let size = figure.content.size();
        let caption = figure.caption.as_ref().map(|text| self.wording.words(text));
        let lines = caption.as_ref().map_or(0, |caption| {
            let width = self.width();
            self.fonts.lines(caption, PrintText::Body, width).len()
        });
        let mut needed = size;
        for _ in 0..lines {
            needed.y += font::line_height(PrintText::Body);
        }
        let room = self.format.content_size() + DVec2::splat(TOLERANCE);
        if !needed.cmple(room).all() {
            return Err(LayoutError::FigureTooLarge);
        }
        self.make_room(needed.y);
        if let Some(caption) = caption {
            let paragraph = self.element(Role::Paragraph);
            self.lines(&caption, PrintText::Body, paragraph, 0.0);
        }
        let at = self.place(0.0);
        let alternative = match &figure.alternative {
            Alternative::Text(text) => Some(self.wording.words(text)),
            Alternative::Missing => Some(String::new()),
            Alternative::Decorative => None,
        };
        let owner = alternative.map_or(Owner::Artifact(Artifact::Layout), |alternative| {
            let role = Role::Figure {
                alternative,
                at,
                size,
            };
            Owner::Element(self.element(role))
        });
        match &figure.content {
            FigureContent::Drawing(drawing) => self.draw_all(drawing, at, owner),
            FigureContent::Picture(picture) => {
                let picture = picture.clone();
                self.draw(owner, Mark::Picture(PlacedPicture { at, picture }));
            }
        }
        self.skip(size.y);
        self.end_block();
        Ok(())
    }

    pub(crate) fn draw_all(&mut self, drawing: &Drawing, at: DVec2, owner: Owner) {
        for shape in &drawing.shapes {
            let mark = self.shape(shape, at);
            self.draw(owner, mark);
        }
    }

    /// A shape of a drawing whose corner lies `at` this place.
    fn shape(&self, shape: &Shape, at: DVec2) -> Mark {
        match shape {
            Shape::Stroke(stroke) => {
                let segments = stroke.path.segments.iter().map(|segment| match *segment {
                    Segment::Line(end) => Segment::Line(at + end),
                    Segment::Cubic(points) => Segment::Cubic(points.map(|point| at + point)),
                });
                Mark::Line(Line {
                    path: Path {
                        start: at + stroke.path.start,
                        segments: segments.collect(),
                    },
                    weight: layout::weight(stroke.weight),
                    colour: layout::colour(stroke.ink),
                    kind: stroke.kind,
                })
            }
            Shape::Label(label) => {
                let style = PrintText::Label;
                let words = self.wording.words(&label.text);
                let text = self.fonts.drawable(&words, style);
                let before = match label.anchor {
                    Anchor::Left => 0.0,
                    Anchor::Middle => 0.5,
                    Anchor::Right => 1.0,
                };
                let size = label.size.millimetres();
                let zoom = size / font::size(style);
                let before = before * zoom * self.fonts.width(&text, style);
                let along = DVec2::from_angle(-label.turn.radians());
                Mark::Text(TextRun {
                    at: at + label.at - along * before,
                    text,
                    style,
                    size,
                    turn: label.turn,
                    colour: layout::colour(label.ink),
                })
            }
        }
    }
}
