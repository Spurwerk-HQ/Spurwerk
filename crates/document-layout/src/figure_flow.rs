// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Figures: drawings and the user's images.

use glam::DVec2;
use spwk_document::api::Alternative;
use spwk_document::api::Anchor;
use spwk_document::api::Drawing;
use spwk_document::api::Figure;
use spwk_document::api::FigureContent;
use spwk_document::api::Label;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document::api::Shape;
use spwk_document::api::Stroke;
use spwk_theme::api::PrintColour;
use spwk_theme::api::PrintText;

use crate::element::Role;
use crate::flow::Flow;
use crate::flow::TOLERANCE;
use crate::font;
use crate::layout;
use crate::layout::Artifact;
use crate::layout::FilledArea;
use crate::layout::LayoutError;
use crate::layout::Line;
use crate::layout::Mark;
use crate::layout::Owner;
use crate::layout::PlacedPicture;
use crate::layout::TextRun;
use crate::layout::Window;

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
        let room = self.content_size + DVec2::splat(TOLERANCE);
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
        // Technical colours and tints are calibrated against white, also in dark documents.
        let far = at + drawing.size;
        let edge = Path {
            start: at,
            segments: vec![
                Segment::Line(DVec2::new(far.x, at.y)),
                Segment::Line(far),
                Segment::Line(DVec2::new(at.x, far.y)),
            ],
        };
        let plate = FilledArea {
            edge,
            colour: PrintColour::Paper.colour(),
        };
        self.draw(Owner::Artifact(Artifact::Layout), Mark::Area(plate));
        self.shapes(&drawing.shapes, at, None, owner);
    }

    fn shapes(&mut self, shapes: &[Shape], at: DVec2, window: Option<Window>, owner: Owner) {
        for shape in shapes {
            let mark = match shape {
                Shape::Stroke(stroke) => Mark::Line(line(stroke, at)),
                Shape::Area(area) => Mark::Area(FilledArea {
                    edge: moved(&area.edge, at),
                    colour: layout::tint(area.ink),
                }),
                Shape::Label(label) => Mark::Text(self.label(label, at)),
                Shape::Cutout(cutout) => {
                    let inner = Window {
                        at: at + cutout.corner,
                        size: cutout.size,
                    };
                    let inner = window.map_or(inner, |outer| outer.common(inner));
                    self.shapes(&cutout.shapes, at, Some(inner), owner);
                    continue;
                }
            };
            self.draw_in(window, owner, mark);
        }
    }

    /// The words of `label` in a drawing whose corner lies `at` this place.
    fn label(&self, label: &Label, at: DVec2) -> TextRun {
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
        TextRun {
            at: at + label.at - along * before,
            text,
            style,
            size,
            turn: label.turn,
            colour: layout::colour(label.ink),
        }
    }
}

/// The line of `stroke` in a drawing whose corner lies `at` this place.
fn line(stroke: &Stroke, at: DVec2) -> Line {
    Line {
        path: moved(&stroke.path, at),
        width: layout::width(stroke.weight),
        colour: layout::colour(stroke.ink),
        pattern: layout::pattern(stroke.kind),
    }
}

/// `path` in a drawing whose corner lies `at` this place.
fn moved(path: &Path, at: DVec2) -> Path {
    let segments = path.segments.iter().map(|segment| match *segment {
        Segment::Line(end) => Segment::Line(at + end),
        Segment::Cubic(points) => Segment::Cubic(points.map(|point| at + point)),
    });
    Path {
        start: at + path.start,
        segments: segments.collect(),
    }
}

impl Window {
    /// The area in both.
    fn common(self, other: Self) -> Self {
        let at = self.at.max(other.at);
        let end = (self.at + self.size).min(other.at + other.size);
        Self {
            at,
            size: (end - at).max(DVec2::ZERO),
        }
    }
}
