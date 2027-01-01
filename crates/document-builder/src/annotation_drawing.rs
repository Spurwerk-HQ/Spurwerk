// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Draws the drawing objects and the marks of notes of a plan.

use glam::DVec2;
use spwk_document::api::Anchor;
use spwk_document::api::Area;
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
use spwk_track::api::DrawingShape;
use spwk_track::api::Figure;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;
use spwk_track::api::Note;

use crate::room::NoRoom;
use crate::room::Room;
use crate::sheet::Sheet;
use crate::sheet::TEXT_GAP;
use crate::sheet::TOLERANCE;
use crate::sheet::straight;

/// Half the length of the strokes of the cross at the point of a note, in millimetres on paper.
const NOTE_MARK: f64 = 1.0;
/// Half the diagonal of the diamond of a marker, in millimetres on paper.
const MARKER: f64 = 1.5;
/// Half the width of the dot in it.
const MARKER_DOT: f64 = 0.25;

/// The shape of a figure with larger text, if its own is too small to read on a plan where a length
/// of the layout is this many times that on the paper.
pub(crate) fn readable(shape: &DrawingShape, ratio: f64) -> Option<DrawingShape> {
    let least = LABEL_SIZE * ratio;
    match shape {
        DrawingShape::Dimension(dimension) if dimension.text_size < least => {
            let mut dimension = *dimension;
            dimension.text_size = least;
            Some(DrawingShape::Dimension(dimension))
        }
        DrawingShape::Text(label) if label.text_size < least => {
            let mut label = label.clone();
            label.text_size = least;
            Some(DrawingShape::Text(label))
        }
        DrawingShape::Dimension(_)
        | DrawingShape::Text(_)
        | DrawingShape::Line(_)
        | DrawingShape::Rectangle(_)
        | DrawingShape::Ellipse(_)
        | DrawingShape::Path(_)
        | DrawingShape::Note(_)
        | DrawingShape::Marker(_)
        | DrawingShape::Group(_) => None,
    }
}

/// The cross at the point of a note.
pub(crate) fn note_mark(at: DVec2) -> [Shape; 2] {
    [DVec2::ONE, DVec2::ONE.perp()].map(|way| {
        let half = way * NOTE_MARK;
        straight(at - half, at + half, Ink::Primary, LineWeight::Fine)
    })
}

/// The diamond with a dot at the place of a marker.
pub(crate) fn diamond(at: DVec2) -> [Shape; 2] {
    let corners = [DVec2::Y, DVec2::X, DVec2::NEG_Y, DVec2::NEG_X];
    let [start, others @ ..] = corners.map(|way| at + way * MARKER);
    let segments = others.into_iter().chain([start]);
    let edge = Stroke {
        path: Path {
            start,
            segments: segments.map(Segment::Line).collect(),
        },
        ink: Ink::Primary,
        weight: LineWeight::Fine,
        kind: LineKind::Solid,
    };
    let half = DVec2::X * MARKER_DOT;
    let dot = straight(at - half, at + half, Ink::Primary, LineWeight::Track);
    [Shape::Stroke(edge), dot]
}

/// The colours that a figure can take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawingInks {
    /// The colour of its lines without one of its own.
    pub(crate) usual: Ink,
    /// Its own colour, if it has one.
    pub(crate) own: Option<Ink>,
}

const fn kind(line: LineType) -> LineKind {
    match line {
        LineType::Solid => LineKind::Solid,
        LineType::Dashed => LineKind::Dashed,
        LineType::Dotted => LineKind::Dotted,
        LineType::DashDot => LineKind::DashDot,
        LineType::DashDotDot => LineKind::DashDotDot,
        LineType::Centre => LineKind::Centre,
        LineType::Phantom => LineKind::Phantom,
    }
}

impl Sheet {
    /// The area that `figure` fills with `ink`.
    pub(crate) fn area(
        &self,
        figure: Figure<'_>,
        ink: Ink,
        room: Room,
    ) -> Result<Option<Shape>, NoRoom> {
        if !figure.look.is_filled || !figure.shape.encloses_area() {
            return Ok(None);
        }
        let edge = figure.shape.area_edge(self.tolerance(), room.left());
        let edge = self.course(&edge.ok_or(NoRoom)?);
        Ok(edge.map(|edge| Shape::Area(Area { edge, ink })))
    }

    /// The lines and the words of `figure`. Without a colour of its own, its words and dimension
    /// lines are in the inks for text.
    pub(crate) fn figure(
        &self,
        figure: Figure<'_>,
        inks: DrawingInks,
        room: Room,
    ) -> Result<Vec<Shape>, NoRoom> {
        let enlarged = readable(figure.shape, self.ratio);
        let shape = enlarged.as_ref().unwrap_or(figure.shape);
        let is_dimension = matches!(shape, DrawingShape::Dimension(_));
        let usual = if is_dimension {
            Ink::Secondary
        } else {
            inks.usual
        };
        let ink = inks.own.unwrap_or(usual);
        let lines = shape.lines_within(self.tolerance(), room.left());
        let lines = lines.ok_or(NoRoom)?;
        let paths = lines.iter().filter_map(|line| self.course(line));
        let strokes = paths.map(|path| {
            Shape::Stroke(Stroke {
                path,
                ink,
                weight: self.weight(figure.look.width),
                kind: kind(figure.look.line),
            })
        });
        let mut shapes: Vec<_> = strokes.collect();
        let words_ink = |usual| inks.own.unwrap_or(usual);
        match shape {
            DrawingShape::Dimension(dimension) => {
                let gap = Length::from_millimetres(TEXT_GAP * self.ratio);
                let place = dimension.middle().shifted(gap);
                let figures = Text::Length(dimension.length());
                let label = Label::new(
                    DVec2::ZERO,
                    Anchor::Middle,
                    figures,
                    words_ink(Ink::Secondary),
                );
                shapes.push(self.written(label, place, dimension.text_size));
            }
            DrawingShape::Text(text) => {
                for (number, line) in (0..).zip(text.lines()) {
                    let words = Text::Plain(line.to_owned());
                    let label =
                        Label::new(DVec2::ZERO, Anchor::Left, words, words_ink(Ink::Primary));
                    shapes.push(self.written(label, text.line_start(number), text.text_size));
                }
            }
            DrawingShape::Marker(marker) => shapes.extend(diamond(self.place(marker.at))),
            DrawingShape::Line(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_)
            | DrawingShape::Note(_)
            | DrawingShape::Group(_) => {}
        }
        Ok(shapes)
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

    fn course(&self, points: &[DVec2]) -> Option<Path> {
        let mut points = points.iter().map(|point| self.place(*point));
        let start = points.next()?;
        let segments = points.map(Segment::Line).collect();
        Some(Path { start, segments })
    }

    /// How far on the layout a drawn curve may leave the true one.
    fn tolerance(&self) -> Length {
        Length::from_millimetres(TOLERANCE * self.ratio)
    }

    fn weight(&self, width: LineWidth) -> LineWeight {
        match width {
            LineWidth::Usual => LineWeight::Fine,
            LineWidth::Heavy => LineWeight::Track,
            LineWidth::Real(width) => LineWeight::Width(width * self.ratio.recip()),
        }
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
    use std::sync::Arc;

    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::ObjectId;
    use spwk_track::api::Dimension;
    use spwk_track::api::DrawingLook;
    use spwk_track::api::DrawingObject;
    use spwk_track::api::Frame;
    use spwk_track::api::Group;
    use spwk_track::api::ImportedAs;
    use spwk_track::api::Marker;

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

    fn object(shape: DrawingShape) -> DrawingObject {
        let [id, layer] = [2, 1].map(|id| ObjectId::new(id).unwrap());
        DrawingObject::new(id, layer, shape.into())
    }

    fn drawn(object: &DrawingObject, inks: DrawingInks) -> Vec<Shape> {
        let figures = object.figures();
        figures
            .flat_map(|figure| SHEET.figure(figure, inks, Room::for_plan()).unwrap())
            .collect()
    }

    fn area_of(object: &DrawingObject, ink: Ink) -> Option<Shape> {
        let figure = object.figures().next()?;
        SHEET.area(figure, ink, Room::for_plan()).unwrap()
    }

    const INKS: DrawingInks = DrawingInks {
        usual: Ink::Layer([1, 2, 3]),
        own: None,
    };

    fn labels(shapes: Vec<Shape>) -> Vec<Label> {
        let labels = shapes.into_iter().filter_map(|shape| match shape {
            Shape::Label(label) => Some(label),
            Shape::Stroke(_) | Shape::Area(_) | Shape::Cutout(_) => None,
        });
        labels.collect()
    }

    #[test]
    fn text_has_its_size_to_scale_and_runs_as_on_the_layout() {
        let labels = labels(drawn(&object(text(60.0)), INKS));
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
    fn a_marker_is_a_diamond_of_the_same_size_at_every_scale() {
        let marker = DrawingShape::Marker(Marker {
            at: DVec2::new(50.0, -20.0),
            imported_as: Arc::new(ImportedAs {
                tool: String::new(),
                brand: String::new(),
                number: String::new(),
                name: "943".to_owned(),
            }),
        });
        let shapes = drawn(&object(marker), INKS);
        let [Shape::Stroke(edge), Shape::Stroke(_)] = shapes.as_slice() else {
            panic!("{shapes:?}");
        };
        assert_eq!(edge.ink, Ink::Primary);
        assert_eq!(edge.path.start, DVec2::new(5.0, 2.0 + MARKER));
        assert_eq!(edge.path.segments.len(), 4);
    }

    #[test]
    fn text_is_never_too_small_to_read() {
        assert_eq!(readable(&text(60.0), SHEET.ratio), None);
        let labels = labels(drawn(&object(text(1.0)), INKS));
        let group = DrawingShape::Group(Group {
            figures: vec![text(1.0).into()],
            imported_as: None,
        });
        let within = self::labels(drawn(&object(group), INKS));
        assert_eq!(within.len(), 2);
        for label in labels.into_iter().chain(within) {
            assert!((label.size.millimetres() - LABEL_SIZE.millimetres()).abs() < 1e-9);
        }
    }

    #[test]
    fn a_drawing_of_its_own_look_keeps_it_to_scale() {
        let frame = Frame::between(DVec2::ZERO, DVec2::new(200.0, 100.0));
        let own = Ink::Own([200, 0, 0]);
        let inks = DrawingInks {
            own: Some(own),
            ..INKS
        };
        let platform = DrawingObject {
            look: DrawingLook {
                width: LineWidth::Real(Length::from_millimetres(20.0)),
                line: LineType::Dotted,
                is_filled: true,
                colour: None,
            },
            ..object(DrawingShape::Rectangle(frame))
        };
        let Some(Shape::Area(area)) = area_of(&platform, own) else {
            panic!("no area");
        };
        assert_eq!((area.ink, area.edge.segments.len()), (own, 4));
        assert_eq!(area_of(&object(platform.shape.clone()), own), None);
        let shapes = drawn(&platform, inks);
        let [Shape::Stroke(stroke)] = shapes.as_slice() else {
            panic!("not one line: {shapes:?}");
        };
        assert_eq!((stroke.ink, stroke.kind), (own, LineKind::Dotted));
        let width = LineWeight::Width(Length::from_millimetres(2.0));
        assert_eq!(stroke.weight, width);
        let labels = labels(drawn(&object(text(60.0)), inks));
        assert!(labels.iter().all(|label| label.ink == own));
    }

    #[test]
    fn a_dimension_line_names_its_length_on_the_layout() {
        let shape = DrawingShape::Dimension(Dimension {
            ends: [DVec2::ZERO, DVec2::X * 250.0],
            anchors: [None; 2],
            offset: Length::from_millimetres(30.0),
            text_size: Length::from_millimetres(40.0),
        });
        let shapes = drawn(&object(shape), INKS);
        let is_secondary = |shape: &Shape| match shape {
            Shape::Stroke(stroke) => stroke.ink == Ink::Secondary,
            Shape::Label(label) => label.ink == Ink::Secondary,
            Shape::Area(_) | Shape::Cutout(_) => false,
        };
        assert!(shapes.iter().all(is_secondary));
        let length = Length::from_millimetres(250.0);
        let labels = labels(shapes);
        assert_eq!(labels.len(), 1);
        assert_eq!(labels.first().unwrap().text, Text::Length(length));
    }
}
