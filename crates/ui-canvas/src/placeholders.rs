// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The pieces whose articles are missing, as they are drawn and searched (design system 14 §2).

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::Color32;
use eframe::egui::Rect;
use eframe::egui::StrokeKind;
use eframe::egui::Vec2;
use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::PatternToken;
use spwk_track::api::Piece;
use spwk_track::api::StandIn;
use spwk_track::api::TrackPlan;

use crate::annotations::distance_from_line;
use crate::dashes::dashes;
use crate::look::Input;
use crate::look::Look;
use crate::marks::Marks;
use crate::marks::SYMBOL_POINTS;

/// The most dashes in a view; the ways to further joints are solid.
const MOST_DASHES: usize = 20_000;

/// The seen placeholders by the IDs of their pieces.
#[derive(Debug, Default)]
pub(crate) struct Placeholders(BTreeMap<ObjectId, Placeholder>);

/// What stands on the plan for a piece without a shape.
#[derive(Debug)]
pub(crate) struct Placeholder {
    pub(crate) piece: Arc<Piece>,
    pub(crate) colour: Color32,
    pub(crate) stand_in: StandIn,
    pub(crate) bounds: Bounds,
    input: Input,
}

impl Placeholders {
    /// Those of `plan` whose layers are seen.
    pub(crate) fn of(plan: &TrackPlan, look: &Look) -> Self {
        let placeholders = plan.pieces().filter_map(|piece| {
            let stand_in = plan.stand_in(piece.id)?;
            let ([red, green, blue, alpha], input) = look.of_layer(piece.layer)?;
            let joints = stand_in.joints.iter().map(|joint| Bounds::at(*joint));
            let placeholder = Placeholder {
                piece: Arc::clone(piece),
                colour: Color32::from_rgba_premultiplied(red, green, blue, alpha),
                bounds: joints.fold(Bounds::at(stand_in.place), Bounds::union),
                stand_in,
                input,
            };
            Some((piece.id, placeholder))
        });
        Self(placeholders.collect())
    }

    pub(crate) fn get(&self, id: ObjectId) -> Option<&Placeholder> {
        self.0.get(&id)
    }

    /// Those that reach into `view`.
    pub(crate) fn near(&self, view: Bounds) -> impl Iterator<Item = &Placeholder> {
        let placeholders = self.0.values();
        placeholders.filter(move |placeholder| placeholder.bounds.meets(view))
    }

    /// The extent of all of them.
    pub(crate) fn bounds(&self) -> Option<Bounds> {
        let bounds = self.0.values().map(|placeholder| placeholder.bounds);
        bounds.reduce(Bounds::union)
    }

    /// Those that take input, with their IDs in order.
    pub(crate) fn open(&self) -> impl Iterator<Item = (ObjectId, &Placeholder)> {
        let placeholders = self.0.iter();
        let open = placeholders.filter(|(_, placeholder)| placeholder.input == Input::Taken);
        open.map(|(id, placeholder)| (*id, placeholder))
    }

    /// The one nearest to `point` within `reach` millimetres, with its distance.
    pub(crate) fn at(&self, point: DVec2, reach: f64) -> Option<(ObjectId, f64)> {
        let distances = self
            .open()
            .map(|(id, placeholder)| (id, placeholder.distance(point)));
        distances
            .filter(|(_, distance)| *distance <= reach)
            .min_by(|(_, one), (_, other)| one.total_cmp(other))
    }
}

impl Placeholder {
    /// How far `point` is from the symbol or the way to a joint, in millimetres.
    fn distance(&self, point: DVec2) -> f64 {
        let place = self.stand_in.place;
        let ways = self.stand_in.joints.iter();
        let ways = ways.map(|joint| distance_from_line(place, *joint, point));
        ways.fold(place.distance(point), f64::min)
    }
}

impl Marks<'_> {
    /// Draws `placeholders`, each with dashed ways to its joints and over them a crossed square.
    pub(crate) fn placeholders<'a>(&mut self, placeholders: impl Iterator<Item = &'a Placeholder>) {
        placeholders.fold(MOST_DASHES, |left, placeholder| {
            left - self.placeholder(placeholder, left)
        });
    }

    /// Draws a placeholder with at most `most` dashes and returns how many it has.
    fn placeholder(&mut self, placeholder: &Placeholder, most: usize) -> usize {
        let mut stroke = self
            .kit
            .stroke(LengthToken::StrokeControl, ColourToken::TextPrimary);
        stroke.color = placeholder.colour;
        let pattern = self.kit.theme().pattern(PatternToken::Dash);
        let place = self.camera.to_screen(placeholder.stand_in.place, self.view);
        let pattern = [pattern.dash.get(), pattern.gap.get()];
        let seen = self.view.expand(stroke.width);
        let mut drawn = 0;
        for joint in &placeholder.stand_in.joints {
            let way = [place, self.camera.to_screen(*joint, self.view)];
            let dashes = dashes(&way, &pattern, seen, most - drawn);
            let dashes = dashes.filter(|dashes| self.points.fine.take(way.len() * dashes.len()));
            if let Some(dashes) = dashes {
                drawn += dashes.len();
                for dash in dashes {
                    self.painter.line_segment(dash, stroke);
                }
            } else if self.points.rough.take(way.len()) {
                self.painter.line_segment(way, stroke);
            }
        }
        if !self.points.fine.take(SYMBOL_POINTS) {
            self.rough_symbol(place, placeholder.colour);
            return drawn;
        }
        let square = self.symbol(placeholder.stand_in.place);
        let fill = self.kit.colour(ColourToken::CanvasBackground);
        self.painter
            .rect(square, 0.0, fill, stroke, StrokeKind::Middle);
        for diagonal in [
            [square.left_top(), square.right_bottom()],
            [square.left_bottom(), square.right_top()],
        ] {
            self.painter.line_segment(diagonal, stroke);
        }
        drawn
    }

    /// The outline of a selected placeholder, as it lies after `movement`.
    pub(crate) fn outline_of_placeholder(&self, placeholder: &Placeholder, movement: Placement) {
        let stroke = self.kit.stroke(
            LengthToken::StrokeSelectionIndicator,
            ColourToken::SelectionIndicator,
        );
        let square = self.symbol(movement.point(placeholder.stand_in.place));
        let outline = square.expand(self.kit.length(LengthToken::Space1));
        self.painter
            .rect_stroke(outline, 0.0, stroke, StrokeKind::Middle);
    }

    fn symbol(&self, place: DVec2) -> Rect {
        let size = Vec2::splat(self.kit.length(LengthToken::SizeIconSmall));
        Rect::from_center_size(self.camera.to_screen(place, self.view), size)
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Context;
    use eframe::egui::LayerId;
    use eframe::egui::Painter;
    use eframe::egui::Pos2;
    use spwk_ui_kit::api::Kit;
    use spwk_ui_kit::api::Platform;

    use super::*;
    use crate::camera::Camera;
    use crate::test_plan::with_placeholder;
    use crate::view_points::ViewPoints;

    #[test]
    fn a_way_without_dashes_left_is_solid() {
        let kit = Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows);
        let project = with_placeholder();
        let placeholders = Placeholders::of(project.track(), &Look::of(&project, &kit));
        let (_, placeholder) = placeholders.open().next().unwrap();
        let view = Rect::from_min_size(Pos2::ZERO, Vec2::splat(400.0));
        let mut marks = Marks {
            painter: Painter::new(Context::default(), LayerId::background(), view),
            kit: &kit,
            camera: Camera::default(),
            view,
            points: ViewPoints::default(),
        };
        let all = marks.placeholder(placeholder, MOST_DASHES);
        assert!(all > 2, "{all}");
        assert_eq!(marks.placeholder(placeholder, all), all);
        assert!(marks.placeholder(placeholder, all - 1) < all);
        assert_eq!(marks.placeholder(placeholder, 0), 0);
    }
}
