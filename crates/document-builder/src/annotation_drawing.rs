// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Draws the drawing objects and the marks of notes of a plan.

use glam::DVec2;
use spwk_document::api::Anchor;
use spwk_document::api::Ink;
use spwk_document::api::LABEL_SIZE;
use spwk_document::api::Label;
use spwk_document::api::LineKind;
use spwk_document::api::LineWeight;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document::api::Shape;
use spwk_document::api::Stroke;
use spwk_document::api::Text;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::DrawingShape;
use spwk_track::api::Note;

use crate::sheet::Sheet;
use crate::sheet::TEXT_GAP;
use crate::sheet::TOLERANCE;
use crate::sheet::straight;

/// Half the length of the strokes of the cross at the point of a note, in millimetres on paper.
const NOTE_MARK: f64 = 1.0;

/// `shape` with text that is large enough to read in a plan of this scale.
pub(crate) fn readable(shape: &DrawingShape, scale: Scale) -> DrawingShape {
    let mut shape = shape.clone();
    let least = LABEL_SIZE * scale.ratio();
    let size = match &mut shape {
        DrawingShape::Dimension(dimension) => &mut dimension.text_size,
        DrawingShape::Text(label) => &mut label.text_size,
        DrawingShape::Line(_)
        | DrawingShape::Rectangle(_)
        | DrawingShape::Ellipse(_)
        | DrawingShape::Note(_) => return shape,
    };
    if *size < least {
        *size = least;
    }
    shape
}

/// The cross at the point of a note.
pub(crate) fn note_mark(at: DVec2) -> [Shape; 2] {
    [DVec2::ONE, DVec2::ONE.perp()].map(|way| {
        let half = way * NOTE_MARK;
        straight(at - half, at + half, Ink::Primary, LineWeight::Fine)
    })
}

impl Sheet {
    /// The lines of `shape` in `ink` and its text in the inks for text.
    pub(crate) fn drawing(&self, shape: &DrawingShape, ink: Ink) -> Vec<Shape> {
        let tolerance = Length::from_millimetres(TOLERANCE * self.ratio);
        let is_dimension = matches!(shape, DrawingShape::Dimension(_));
        let ink = if is_dimension { Ink::Secondary } else { ink };
        let lines = shape.lines(tolerance).into_iter();
        let mut shapes: Vec<_> = lines.filter_map(|line| self.outline(&line, ink)).collect();
        match shape {
            DrawingShape::Dimension(dimension) => {
                let gap = Length::from_millimetres(TEXT_GAP * self.ratio);
                let place = dimension.middle().shifted(gap);
                let figures = Text::Length(dimension.length());
                let label = Label::new(DVec2::ZERO, Anchor::Middle, figures, Ink::Secondary);
                shapes.push(self.written(label, place, dimension.text_size));
            }
            DrawingShape::Text(text) => {
                for (number, line) in (0..).zip(text.lines()) {
                    let words = Text::Plain(line.to_owned());
                    let label = Label::new(DVec2::ZERO, Anchor::Left, words, Ink::Primary);
                    shapes.push(self.written(label, text.line_start(number), text.text_size));
                }
            }
            DrawingShape::Line(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Note(_) => {}
        }
        shapes
    }

    /// The mark of `note` with its number in the list of notes.
    pub(crate) fn note(&self, note: &Note, number: usize) -> Vec<Shape> {
        let at = self.place(note.at);
        let mut shapes = note_mark(at).to_vec();
        let beside = at + DVec2::new(NOTE_MARK + TEXT_GAP, NOTE_MARK);
        let number = Text::Plain(number.to_string());
        let label = Label::new(beside, Anchor::Left, number, Ink::Primary);
        shapes.push(Shape::Label(label));
        shapes
    }

    fn outline(&self, points: &[DVec2], ink: Ink) -> Option<Shape> {
        let mut points = points.iter().map(|point| self.place(*point));
        let start = points.next()?;
        let segments = points.map(Segment::Line).collect();
        Some(Shape::Stroke(Stroke {
            path: Path { start, segments },
            ink,
            weight: LineWeight::Fine,
            kind: LineKind::Solid,
        }))
    }

    /// `label` along `place` of the layout, where its text has this size.
    fn written(&self, label: Label, place: Pose, size: Length) -> Shape {
        Shape::Label(Label {
            at: self.place(place.position),
            size: size * self.ratio.recip(),
            turn: place.direction,
            ..label
        })
    }
}

#[cfg(test)]
mod tests {
    use spwk_shared_kernel::api::Angle;
    use spwk_track::api::Dimension;

    use super::*;

    const SHEET: Sheet = Sheet {
        origin: DVec2::ZERO,
        plan: DVec2::splat(100.0),
        corner: DVec2::ZERO,
        ratio: 10.0,
    };

    fn text(size: f64) -> DrawingShape {
        DrawingShape::Text(spwk_track::api::Label {
            start: Pose::new(DVec2::new(50.0, -20.0), Angle::QUARTER_TURN),
            text_size: Length::from_millimetres(size),
            text: "Harbour\nSiding".to_owned(),
        })
    }

    fn labels(shapes: Vec<Shape>) -> Vec<Label> {
        let labels = shapes.into_iter().filter_map(|shape| match shape {
            Shape::Label(label) => Some(label),
            Shape::Stroke(_) | Shape::Cutout(_) => None,
        });
        labels.collect()
    }

    #[test]
    fn text_has_its_size_to_scale_and_runs_as_on_the_layout() {
        let labels = labels(SHEET.drawing(&text(60.0), Ink::Layer([1, 2, 3])));
        let [first, second] = labels.as_slice() else {
            panic!("not two lines: {labels:?}");
        };
        assert_eq!(first.at, DVec2::new(5.0, 2.0));
        assert_eq!(first.turn, Angle::QUARTER_TURN);
        assert_eq!(first.ink, Ink::Primary);
        assert!((first.size.millimetres() - 6.0).abs() < 1e-9);
        // The next line lies to the right of one that runs upwards.
        assert!(second.at.x > first.at.x && (second.at.y - first.at.y).abs() < 1e-9);
    }

    #[test]
    fn text_is_never_too_small_to_read() {
        let scale = Scale::new(10.0).unwrap();
        assert_eq!(readable(&text(60.0), scale), text(60.0));
        let labels = labels(SHEET.drawing(&readable(&text(1.0), scale), Ink::Primary));
        for label in labels {
            assert!((label.size.millimetres() - LABEL_SIZE.millimetres()).abs() < 1e-9);
        }
    }

    #[test]
    fn a_dimension_line_names_its_length_on_the_layout() {
        let shape = DrawingShape::Dimension(Dimension {
            ends: [DVec2::ZERO, DVec2::X * 250.0],
            anchors: [None; 2],
            offset: Length::from_millimetres(30.0),
            text_size: Length::from_millimetres(40.0),
        });
        let shapes = SHEET.drawing(&shape, Ink::Layer([1, 2, 3]));
        let is_secondary = |shape: &Shape| match shape {
            Shape::Stroke(stroke) => stroke.ink == Ink::Secondary,
            Shape::Label(label) => label.ink == Ink::Secondary,
            Shape::Cutout(_) => false,
        };
        assert!(shapes.iter().all(is_secondary));
        let length = Length::from_millimetres(250.0);
        let labels = labels(shapes);
        assert_eq!(labels.len(), 1);
        assert_eq!(labels.first().unwrap().text, Text::Length(length));
    }
}
