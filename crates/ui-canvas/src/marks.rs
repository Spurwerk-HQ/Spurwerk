// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What lies over the track: the selection, the focus and the feedback of the tools.

use std::iter;

use eframe::egui::Align2;
use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::Vec2;
use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;
use spwk_track::api::Insulation;
use spwk_track::api::Piece;
use spwk_ui_kit::api::Kit;

use crate::camera::Camera;
use crate::view_points::ViewPoints;

/// How far a drawn outline may leave the curve, in points.
const OUTLINE_TOLERANCE: f32 = 0.1;
/// The points that a symbol counts as.
pub(crate) const SYMBOL_POINTS: usize = 16;
/// The points that a filled square in place of a symbol counts as.
const SQUARE_POINTS: usize = 2;
/// The points that a handle counts as.
const HANDLE_POINTS: usize = 8;
/// The points that the bar across a rail counts as.
const BAR_POINTS: usize = 2;

/// Draws marks over the plan in one frame.
pub(crate) struct Marks<'a> {
    pub(crate) painter: Painter,
    pub(crate) kit: &'a Kit,
    pub(crate) camera: Camera,
    pub(crate) view: Rect,
    pub(crate) points: ViewPoints,
}

impl Marks<'_> {
    /// The outline of a selected piece, as it lies after `movement`.
    pub(crate) fn outline(&mut self, piece: &Piece, half_width: f64, movement: Placement) {
        for curve in piece.curves() {
            self.outline_of_curve(&curve.placed(movement), half_width);
        }
    }

    /// The outline of track along `curve`, or around a straight line between its ends once few
    /// points are left.
    pub(crate) fn outline_of_curve(&mut self, curve: &Curve, half_width: f64) {
        let stroke = self.kit.stroke(
            LengthToken::StrokeSelectionIndicator,
            ColourToken::SelectionIndicator,
        );
        if let Some(along) = self.along(curve, 2) {
            let outline = self.around(&along, curve, half_width + self.camera.reach(stroke.width));
            self.painter.add(Shape::closed_line(outline, stroke));
        }
    }

    /// Draws a line along `curve`.
    pub(crate) fn line_along(&mut self, curve: &Curve, stroke: Stroke) {
        if let Some(along) = self.along(curve, 1) {
            let points = along.iter();
            let points = points.map(|point| self.camera.to_screen(*point, self.view));
            self.painter.add(Shape::line(points.collect(), stroke));
        }
    }

    /// Points of `curve`, between which straight lines look like it, for `lines` lines along it.
    /// Once few points are left these are its ends, and then there are none.
    fn along(&mut self, curve: &Curve, lines: usize) -> Option<Vec<DVec2>> {
        if !self.points.fine.is_used_up() {
            let tolerance = Length::from_millimetres(self.camera.reach(OUTLINE_TOLERANCE));
            let along = curve.polyline(tolerance);
            if self.points.fine.take(along.len() * lines) {
                return Some(along);
            }
        }
        let ends = vec![curve.start().position, curve.end().position];
        self.points.rough.take(ends.len() * lines).then_some(ends)
    }

    /// The points on both sides of `curve`, which has the points `along`, in the order of a closed
    /// line.
    fn around(&self, along: &[DVec2], curve: &Curve, distance: f64) -> Vec<Pos2> {
        let directions = iter::once(curve.start().tangent())
            .chain(along.windows(3).filter_map(|points| match points {
                [before, _, after] => (*after - *before).try_normalize(),
                _ => None,
            }))
            .chain([curve.end().tangent()]);
        let sides: Vec<(DVec2, DVec2)> = along
            .iter()
            .zip(directions)
            .map(|(point, direction)| (*point, direction.perp() * distance))
            .collect();
        let there = sides.iter().map(|(point, side)| *point + *side);
        let back = sides.iter().rev().map(|(point, side)| *point - *side);
        there
            .chain(back)
            .map(|point| self.camera.to_screen(point, self.view))
            .collect()
    }

    /// Bars across the rails that an insulated joint at `end` interrupts, `half_gauge` millimetres
    /// beside the middle of the track.
    pub(crate) fn insulation(&mut self, end: Pose, insulation: Insulation, half_gauge: f64) {
        let stroke = self.kit.stroke(
            LengthToken::StrokeSelectionIndicator,
            ColourToken::TextPrimary,
        );
        let left = end.tangent().perp();
        let half = left
            * self
                .camera
                .reach(self.kit.length(LengthToken::SizeHandle) / 2.0);
        let rails = [
            (insulation.interrupts_left(), left),
            (insulation.interrupts_right(), -left),
        ];
        for (_, side) in rails
            .into_iter()
            .filter(|(is_interrupted, _)| *is_interrupted)
        {
            if !self.points.take(BAR_POINTS) {
                return;
            }
            let rail = end.position + side * half_gauge;
            let ends = [rail - half, rail + half];
            let ends = ends.map(|point| self.camera.to_screen(point, self.view));
            self.painter.line_segment(ends, stroke);
        }
    }

    /// The handles at the ends of a selected piece.
    pub(crate) fn handles(&mut self, piece: &Piece, movement: Placement) {
        let size = Vec2::splat(self.kit.length(LengthToken::SizeHandle));
        let fill = self.kit.colour(ColourToken::CanvasBackground);
        let stroke = self
            .kit
            .stroke(LengthToken::StrokeControl, ColourToken::SelectionIndicator);
        for (_, end) in piece.endpoints() {
            if !self.points.take(HANDLE_POINTS) {
                return;
            }
            let at = self
                .camera
                .to_screen(movement.point(end.position), self.view);
            let handle = Rect::from_center_size(at, size);
            self.painter
                .rect(handle, 0.0, fill, stroke, StrokeKind::Middle);
        }
    }

    /// A filled square in place of a symbol at `at`, once few points are left.
    pub(crate) fn rough_symbol(&mut self, at: Pos2, colour: Color32) {
        if self.points.rough.take(SQUARE_POINTS) {
            let size = Vec2::splat(self.kit.length(LengthToken::SizeHandle));
            let square = Rect::from_center_size(at, size);
            self.painter.rect_filled(square, 0.0, colour);
        }
    }

    /// The ring at the endpoint that the held piece joins.
    pub(crate) fn snap_ring(&self, at: DVec2) {
        let radius = self.kit.length(LengthToken::SizeTargetMin) / 2.0;
        let stroke = self
            .kit
            .stroke(LengthToken::StrokeControl, ColourToken::AccentEdge);
        let at = self.camera.to_screen(at, self.view);
        self.painter.circle_stroke(at, radius, stroke);
    }

    /// A line of text below `pointer`, or above it where the view ends; returns its place.
    pub(crate) fn label(&self, pointer: Pos2, text: String) -> Rect {
        let gap = self.kit.length(LengthToken::Space4);
        let padding = Vec2::splat(self.kit.length(LengthToken::Space1));
        let font = self.kit.font(TextToken::NumberCaption);
        let colour = self.kit.colour(ColourToken::TextPrimary);
        let text = self.painter.layout_no_wrap(text, font, colour);
        let room = self.view.shrink2(padding);
        let below = pointer + Vec2::splat(gap);
        let left = below.x.min(room.right() - text.size().x).max(room.left());
        let is_below = below.y + text.size().y <= room.bottom();
        let place = if is_below {
            Align2::LEFT_TOP.anchor_size(Pos2::new(left, below.y), text.size())
        } else {
            Align2::LEFT_BOTTOM.anchor_size(Pos2::new(left, pointer.y - gap), text.size())
        };
        let fill = self.kit.colour(ColourToken::SurfaceRaised);
        let border = self
            .kit
            .stroke(LengthToken::StrokeHairline, ColourToken::BorderHairline);
        let ground = place.expand2(padding);
        self.painter
            .rect(ground, 0.0, fill, border, StrokeKind::Outside);
        self.painter.galley(place.min, text, colour);
        ground
    }

    /// The rectangle that is drawn around objects to select them.
    pub(crate) fn band(&self, from: DVec2, to: DVec2) {
        let corners = [from, to].map(|corner| self.camera.to_screen(corner, self.view));
        let band = Rect::from_two_pos(corners[0], corners[1]);
        let stroke = self
            .kit
            .stroke(LengthToken::StrokeHairline, ColourToken::SelectionIndicator);
        self.painter
            .rect_stroke(band, 0.0, stroke, StrokeKind::Middle);
    }
}
