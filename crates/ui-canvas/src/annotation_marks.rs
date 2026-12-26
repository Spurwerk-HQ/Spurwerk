// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How drawing objects look on the canvas (design system 14 §2).

use eframe::egui::Color32;
use eframe::egui::FontId;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::Vec2;
use eframe::egui::emath::Rot2;
use eframe::egui::emath::TSTransform;
use eframe::egui::epaint::TextShape;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::LinePattern;
use spwk_theme::api::TextToken;
use spwk_track::api::Dimension;
use spwk_track::api::DrawingShape;
use spwk_track::api::Frame;
use spwk_track::api::Label;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;
use spwk_track::api::Marker;
use spwk_track::api::Note;

use crate::dashes::dashes;
use crate::look::DrawnLook;
use crate::marks::Marks;

/// How much wider a heavy line is than a usual one.
const HEAVY: f32 = 2.0;
/// How far a drawn curve may leave the true one, in points.
const TOLERANCE: f32 = 0.1;
/// The sizes in points at which the glyphs are made. Others are scaled from them, so that zooming
/// does not make glyphs of every size.
const GLYPH_SIZES: [f32; 4] = [8.0, 16.0, 32.0, 64.0];
/// Text that is smaller on the screen, in points, is not readable and drawn as a line.
const READABLE: f32 = 3.0;
/// The distance of the figures from their dimension line as a share of their size.
const FIGURE_GAP: f64 = 0.3;
/// The lines of writing on the symbol of a note, as shares of its height.
const WRITING: [f32; 3] = [0.3, 0.5, 0.7];
/// The free edge beside that writing as a share of the width.
const MARGIN: f32 = 0.2;
/// The radius of the dot in a marker as a share of half its height.
const DOT: f32 = 0.3;

/// Which point of a line of text lies at its place.
#[derive(Clone, Copy)]
enum Anchor {
    Start,
    Middle,
}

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

#[expect(
    clippy::cast_possible_truncation,
    reason = "the screen has no finer lengths and angles"
)]
const fn on_screen(value: f64) -> f32 {
    value as f32
}

impl Marks<'_> {
    /// Draws the lines and the words of `shape` in this look; `figures` words the length of a
    /// dimension line.
    pub(crate) fn drawing(
        &self,
        shape: &DrawingShape,
        look: DrawnLook,
        figures: impl Fn(Length) -> String,
    ) {
        let tolerance = Length::from_millimetres(self.camera.reach(TOLERANCE));
        let colour = look.colour;
        let stroke = Stroke::new(self.width_of(look.width), colour);
        let pattern = pattern_of(look.line).dashes().iter();
        let pattern: Vec<_> = pattern
            .map(|share| on_screen(share * f64::from(stroke.width)))
            .collect();
        for line in shape.lines(tolerance) {
            let points = line.into_iter();
            let points = points.map(|point| self.camera.to_screen(point, self.view));
            let points: Vec<_> = points.collect();
            if pattern.is_empty() {
                self.painter.add(Shape::line(points, stroke));
            } else {
                let seen = dashes(&points, &pattern, self.view.expand(stroke.width));
                let seen = seen.into_iter();
                self.painter
                    .extend(seen.map(|dash| Shape::line(dash.to_vec(), stroke)));
            }
        }
        match shape {
            DrawingShape::Dimension(dimension) => {
                self.figures(dimension, colour, &figures(dimension.length()));
            }
            DrawingShape::Text(label) => self.text(label, colour),
            DrawingShape::Note(note) => {
                self.note(self.camera.to_screen(note.at, self.view), colour);
            }
            DrawingShape::Marker(marker) => {
                self.marker(self.camera.to_screen(marker.at, self.view), colour);
            }
            DrawingShape::Line(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_)
            | DrawingShape::Group(_) => {}
        }
    }

    /// The width of a line on the screen in points, never thinner than usual.
    fn width_of(&self, width: LineWidth) -> f32 {
        let usual = self.kit.length(LengthToken::StrokeControl);
        match width {
            LineWidth::Usual => usual,
            LineWidth::Heavy => usual * HEAVY,
            LineWidth::Real(width) => on_screen(width.millimetres() * self.camera.scale).max(usual),
        }
    }

    fn figures(&self, dimension: &Dimension, colour: Color32, text: &str) {
        let place = dimension.middle().shifted(dimension.text_size * FIGURE_GAP);
        self.line_of_text(place, dimension.text_size, text, (colour, Anchor::Middle));
    }

    fn text(&self, label: &Label, colour: Color32) {
        for (number, line) in (0..).zip(label.lines()) {
            let place = label.line_start(number);
            self.line_of_text(place, label.text_size, line, (colour, Anchor::Start));
        }
    }

    /// One line of text whose baseline runs along `place`.
    fn line_of_text(
        &self,
        place: Pose,
        size: Length,
        text: &str,
        (colour, anchor): (Color32, Anchor),
    ) {
        let size = on_screen(size.millimetres() * self.camera.scale);

        let mut sizes = GLYPH_SIZES.into_iter();
        let glyphs = sizes.find(|glyphs| *glyphs >= size);
        let [.., largest] = GLYPH_SIZES;
        let glyphs = glyphs.unwrap_or(largest);
        let font = FontId::new(glyphs, self.kit.font(TextToken::Body).family);
        let galley = self.painter.layout_no_wrap(text.to_owned(), font, colour);
        let Some(row) = galley.rows.first() else {
            return;
        };
        let baseline = row.glyphs.first().map_or(0.0, |glyph| glyph.pos.y);
        let before = match anchor {
            Anchor::Start => 0.0,
            Anchor::Middle => galley.size().x / 2.0,
        };
        let angle = on_screen(-place.direction.radians());

        let turn = Rot2::from_angle(angle);
        let scaling = size / glyphs;
        let at = self.camera.to_screen(place.position, self.view);
        if size < READABLE {
            let [from, to] = [-before, galley.size().x - before];
            let ends = [from, to].map(|along| at + turn * (Vec2::X * along * scaling));
            let mut stroke = self
                .kit
                .stroke(LengthToken::StrokeHairline, ColourToken::TextPrimary);
            stroke.color = colour;
            self.painter.line_segment(ends, stroke);
            return;
        }
        let corner = Pos2::ZERO - turn * Vec2::from([before, baseline]);
        let mut shape = TextShape::new(corner, galley, colour).with_angle(angle);
        shape.transform(TSTransform::new(at.to_vec2(), scaling));
        self.painter.add(shape);
    }

    /// The symbol of a note, a sheet with writing on it.
    fn note(&self, at: Pos2, colour: Color32) {
        let size = Vec2::splat(self.kit.length(LengthToken::SizeIconSmall));
        let sheet = Rect::from_center_size(at, size);
        let fill = self.kit.colour(ColourToken::SurfaceRaised);
        let mut stroke = self
            .kit
            .stroke(LengthToken::StrokeControl, ColourToken::TextPrimary);
        stroke.color = colour;
        self.painter
            .rect(sheet, 0.0, fill, stroke, StrokeKind::Middle);
        let margin = size.x * MARGIN;
        for share in WRITING {
            let height = sheet.top() + size.y * share;
            let writing = sheet.left() + margin..=sheet.right() - margin;
            self.painter.hline(writing, height, stroke);
        }
    }

    /// The symbol of a marker, a diamond with a dot in its middle.
    fn marker(&self, at: Pos2, colour: Color32) {
        let half = self.kit.length(LengthToken::SizeIconSmall) / 2.0;
        let corners = [Vec2::UP, Vec2::RIGHT, Vec2::DOWN, Vec2::LEFT].map(|way| at + way * half);
        let fill = self.kit.colour(ColourToken::CanvasBackground);
        let mut stroke = self
            .kit
            .stroke(LengthToken::StrokeControl, ColourToken::TextPrimary);
        stroke.color = colour;
        let diamond = Shape::convex_polygon(corners.to_vec(), fill, stroke);
        self.painter.add(diamond);
        self.painter.circle_filled(at, half * DOT, colour);
    }

    /// The outline of a selected drawing object, as it lies after `movement`.
    pub(crate) fn outline_of_drawing(&self, shape: &DrawingShape, movement: Placement) {
        let stroke = self.kit.stroke(
            LengthToken::StrokeSelectionIndicator,
            ColourToken::SelectionIndicator,
        );
        let gap = self.kit.length(LengthToken::Space1);
        let corners = match shape.clone().placed(movement) {
            DrawingShape::Line([from, to]) => self.around_line(Frame::along(from, to), gap),
            DrawingShape::Dimension(dimension) => {
                let [from, to] = dimension.line();
                self.around_line(Frame::along(from, to), gap)
            }
            DrawingShape::Rectangle(frame) | DrawingShape::Ellipse(frame) => {
                self.around_line(frame, gap)
            }
            shape @ (DrawingShape::Path(_) | DrawingShape::Group(_)) => {
                let bounds = shape.bounds();
                let frame = Frame::between(bounds.least(), bounds.greatest());
                self.around_line(frame, gap)
            }
            DrawingShape::Text(label) => self.around_line(label.frame(), gap),
            DrawingShape::Note(Note { at, .. }) | DrawingShape::Marker(Marker { at, .. }) => {
                let half = self.kit.length(LengthToken::SizeIconSmall) / 2.0;
                self.around_line(Frame::between(at, at), half + gap)
            }
        };
        self.painter.add(Shape::closed_line(corners, stroke));
    }

    /// The corners of `frame` on the screen with `gap` points around it.
    fn around_line(&self, frame: Frame, gap: f32) -> Vec<Pos2> {
        let more = Length::from_millimetres(2.0 * self.camera.reach(gap));
        let frame = Frame {
            width: frame.width + more,
            height: frame.height + more,
            ..frame
        };
        let corners = frame.corners().into_iter();
        corners
            .map(|corner| self.camera.to_screen(corner, self.view))
            .collect()
    }
}
