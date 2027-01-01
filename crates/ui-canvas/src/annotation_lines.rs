// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines of drawing objects on the screen, as finely as the view has room for.

use eframe::egui::Pos2;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use glam::DVec2;
use spwk_shared_kernel::api::Length;
use spwk_theme::api::LinePattern;
use spwk_track::api::DrawingShape;
use spwk_track::api::LineType;
use spwk_track::api::Marker;
use spwk_track::api::Note;

use crate::annotation_marks::on_screen;
use crate::dashes::dashes;
use crate::marks::Marks;
use crate::marks::SYMBOL_POINTS;

/// How far a drawn curve may leave the true one, in points.
const TOLERANCE: f32 = 0.1;
/// The points that the figures of a dimension line count as.
const FIGURES_POINTS: usize = 16;

/// The pattern that shows this type of line.
const fn pattern_of(line: LineType) -> LinePattern {
    match line {
        LineType::Solid => LinePattern::Solid,
        LineType::Dashed => LinePattern::Dashed,
        LineType::Dotted => LinePattern::Dotted,
        LineType::DashDot => LinePattern::DashDot,
        LineType::DashDotDot => LinePattern::DashDotDot,
        LineType::Centre => LinePattern::Centre,
        LineType::Phantom => LinePattern::Phantom,
    }
}

/// The points that the words or the symbol of `shape` count as, one for each letter.
fn points_of_words(shape: &DrawingShape) -> usize {
    match shape {
        DrawingShape::Text(label) => label.text.chars().count(),
        DrawingShape::Dimension(_) => FIGURES_POINTS,
        DrawingShape::Note(_) | DrawingShape::Marker(_) => SYMBOL_POINTS,
        DrawingShape::Line(_)
        | DrawingShape::Rectangle(_)
        | DrawingShape::Ellipse(_)
        | DrawingShape::Path(_)
        | DrawingShape::Group(_) => 0,
    }
}

impl Marks<'_> {
    /// The lines of `shape` on the screen, or the dashes of this type of line, if there is room for
    /// them and for its words or its symbol.
    pub(crate) fn fine_lines(
        &mut self,
        shape: &DrawingShape,
        line: LineType,
        width: f32,
    ) -> Option<Vec<Vec<Pos2>>> {
        if !self.points.fine.take(points_of_words(shape)) {
            return None;
        }
        let tolerance = Length::from_millimetres(self.camera.reach(TOLERANCE));
        let lines = |most| shape.lines_within(tolerance, most);
        let lines = self.points.fine.take_lines(lines)?.into_iter();
        let lines: Vec<_> = lines.map(|line| self.on_view(line)).collect();
        let pattern = pattern_of(line).dashes().iter();
        let pattern: Vec<_> = pattern
            .map(|share| on_screen(share * f64::from(width)))
            .collect();
        if pattern.is_empty() {
            return Some(lines);
        }
        let view = self.view.expand(width);
        let mut seen = Vec::new();
        for line in lines {
            let left = &mut self.points.fine;
            let dashes = dashes(&line, &pattern, view, left.count());
            let points = dashes
                .as_ref()
                .map_or(usize::MAX, |dashes| 2 * dashes.len());
            if !left.take(points) {
                return None;
            }
            seen.extend(dashes?.into_iter().map(|dash| dash.to_vec()));
        }
        Some(seen)
    }

    /// Draws straight lines without a pattern in place of `shape`, or a square in place of its
    /// symbol, while there is room for that.
    pub(crate) fn rough_drawing(&mut self, shape: &DrawingShape, stroke: Stroke) {
        if self.points.rough.is_used_up() {
            return;
        }
        if let DrawingShape::Note(Note { at, .. }) | DrawingShape::Marker(Marker { at, .. }) = shape
        {
            self.rough_symbol(self.camera.to_screen(*at, self.view), stroke.color);
        }
        for line in shape.rough_lines() {
            if !self.points.rough.take(line.len()) {
                return;
            }
            let line = self.on_view(line);
            self.painter.add(Shape::line(line, stroke));
        }
    }

    fn on_view(&self, line: Vec<DVec2>) -> Vec<Pos2> {
        let points = line.into_iter();
        points
            .map(|point| self.camera.to_screen(point, self.view))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Color32;
    use eframe::egui::Context;
    use eframe::egui::LayerId;
    use eframe::egui::Painter;
    use eframe::egui::Rect;
    use eframe::egui::Vec2;
    use spwk_geometry::api::Pose;
    use spwk_track::api::Frame;
    use spwk_track::api::Label;
    use spwk_ui_kit::api::Kit;
    use spwk_ui_kit::api::Platform;

    use super::*;
    use crate::camera::Camera;
    use crate::look::DrawnLook;
    use crate::points_left::PointsLeft;
    use crate::view_points::ViewPoints;

    /// The numbers of points of the lines that draw `shape` in this type of line, with so many points
    /// left for it as it is and for a rough drawing.
    fn lines(shape: &DrawingShape, line: LineType, left: [usize; 2]) -> Vec<usize> {
        let kit = Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows);
        let view = Rect::from_min_size(Pos2::ZERO, Vec2::splat(400.0));
        let [fine, rough] = left.map(PointsLeft::of);
        let mut marks = Marks {
            painter: Painter::new(Context::default(), LayerId::background(), view),
            kit: &kit,
            camera: Camera::default(),
            view,
            points: ViewPoints { fine, rough },
        };
        let mut look = DrawnLook::usual(Color32::WHITE);
        look.line = line;
        marks.drawing(shape, look, |_| String::new());
        let mut lines = Vec::new();
        marks.painter.for_each_shape(|shape| {
            if let Shape::Path(path) = &shape.shape {
                lines.push(path.points.len());
            }
        });
        lines
    }

    #[test]
    fn a_drawing_without_points_left_is_drawn_roughly_and_then_not() {
        let frame = Frame::between(DVec2::splat(-50.0), DVec2::splat(50.0));
        let ellipse = DrawingShape::Ellipse(frame);
        let plenty = 10_000;
        let none = <[usize; 0]>::default();
        let whole = lines(&ellipse, LineType::Solid, [plenty, 0]);
        let [count] = whole[..] else {
            panic!("{whole:?}");
        };
        assert!(count > 20, "{count}");
        assert_eq!(lines(&ellipse, LineType::Solid, [count, 0]), whole);
        assert_eq!(lines(&ellipse, LineType::Solid, [count - 1, plenty]), [5]);
        assert_eq!(lines(&ellipse, LineType::Solid, [count - 1, 4]), none);

        let dashes = lines(&ellipse, LineType::Dashed, [plenty, 0]).len();
        assert!(dashes > 20, "{dashes}");
        let enough = count + 2 * dashes;
        assert_eq!(lines(&ellipse, LineType::Dashed, [enough, 0]).len(), dashes);
        assert_eq!(lines(&ellipse, LineType::Dashed, [enough - 1, plenty]), [5]);
    }

    #[test]
    fn every_letter_of_a_text_counts() {
        let text = DrawingShape::Text(Label {
            start: Pose::default(),
            text_size: Length::from_millimetres(20.0),
            text: "Station".to_owned(),
        });
        assert_eq!(
            lines(&text, LineType::Solid, [7, 10]),
            <[usize; 0]>::default()
        );
        assert_eq!(lines(&text, LineType::Solid, [6, 10]), [5]);
    }
}
