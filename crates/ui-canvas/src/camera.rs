// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which part of the plan is seen, and how large.

use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Vec2;
use glam::DVec2;
use spwk_geometry::api::Bounds;

/// Points per millimetre at 100 %, where the plan is as large as the layout: 96 per inch.
const FULL_SIZE: f64 = 96.0 / 25.4;
/// The smallest and the largest scale in points per millimetre: a layout of 100 m fits into a
/// window, and a rail is as wide as a finger.
const SCALES: (f64, f64) = (0.005, 80.0);
/// How much one step of the zoom commands enlarges.
const STEP: f64 = 1.25;
/// The free space around the layout when all of it is shown, as a share of the view.
const FIT_MARGIN: f64 = 0.05;

/// The view onto the plan, whose y axis points up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    /// The point in the middle of the view, in millimetres.
    pub(crate) centre: DVec2,
    /// Points per millimetre.
    pub(crate) scale: f64,
}

/// A zoom command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Zoom {
    /// One step larger.
    In,
    /// One step smaller.
    Out,
    /// As large as the layout itself.
    FullSize,
    /// The whole layout.
    Fit,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            centre: DVec2::ZERO,
            scale: 1.0,
        }
    }
}

impl Camera {
    /// The view that shows all of `bounds` in a view of `size`.
    pub(crate) fn fitting(bounds: Bounds, size: Vec2) -> Self {
        let free = 1.0 - 2.0 * FIT_MARGIN;
        let wanted = bounds.size();
        let scale = |length: f32, wanted: f64| f64::from(length) * free / wanted.max(1.0);
        let scale = scale(size.x, wanted.x).min(scale(size.y, wanted.y));
        Self {
            centre: bounds.centre(),
            scale: scale.clamp(SCALES.0, SCALES.1).min(FULL_SIZE),
        }
    }

    /// Where `bounds` lie on the screen, at least `least` points wide and high.
    pub(crate) fn place_of(self, bounds: Bounds, view: Rect, least: f32) -> Rect {
        let corners = [bounds.least(), bounds.greatest()];
        let [one, other] = corners.map(|corner| self.to_screen(corner, view));
        let place = Rect::from_two_pos(one, other);
        Rect::from_center_size(place.center(), place.size().max(Vec2::splat(least)))
    }

    /// The camera after a zoom command; `bounds` is the extent of the plan.
    pub(crate) fn zoomed(self, zoom: Zoom, bounds: Option<Bounds>, size: Vec2) -> Self {
        let scale = match zoom {
            Zoom::In => self.scale * STEP,
            Zoom::Out => self.scale / STEP,
            Zoom::FullSize => FULL_SIZE,
            Zoom::Fit => return bounds.map_or(self, |bounds| Self::fitting(bounds, size)),
        };
        Self {
            scale: scale.clamp(SCALES.0, SCALES.1),
            ..self
        }
    }

    /// The camera at the part `progress` of the way to `other`, which zooms evenly.
    pub(crate) fn towards(self, other: Self, progress: f64) -> Self {
        Self {
            centre: self.centre.lerp(other.centre, progress),
            scale: self.scale * (other.scale / self.scale).powf(progress),
        }
    }

    /// The camera that shows `bounds` with the least movement, at the same scale.
    pub(crate) fn revealing(self, bounds: Bounds, size: Vec2) -> Self {
        let seen = self.seen(size);
        let below = (bounds.least() - seen.least()).min(DVec2::ZERO);
        let above = (bounds.greatest() - seen.greatest()).max(DVec2::ZERO);
        Self {
            centre: self.centre + below + above,
            ..self
        }
    }

    /// The camera `factor` times as close, with the plan under `at` staying there.
    pub(crate) fn zoomed_at(self, factor: f64, at: Pos2, view: Rect) -> Self {
        let before = self.to_plan(at, view);
        let mut camera = Self {
            scale: (self.scale * factor).clamp(SCALES.0, SCALES.1),
            ..self
        };
        camera.centre += before - camera.to_plan(at, view);
        camera
    }

    /// The camera after the plan was pushed by `distance` on the screen.
    pub(crate) fn panned(self, distance: Vec2) -> Self {
        let distance = DVec2::new(f64::from(distance.x), -f64::from(distance.y));
        Self {
            centre: self.centre - distance / self.scale,
            ..self
        }
    }

    /// The point of the plan at a point of the screen.
    pub(crate) fn to_plan(self, at: Pos2, view: Rect) -> DVec2 {
        let from_centre = at - view.center();
        let from_centre = DVec2::new(f64::from(from_centre.x), -f64::from(from_centre.y));
        self.centre + from_centre / self.scale
    }

    /// The point of the screen at a point of the plan.
    pub(crate) fn to_screen(self, point: DVec2, view: Rect) -> Pos2 {
        let from_centre = (point - self.centre) * self.scale;
        let from_centre = DVec2::new(from_centre.x, -from_centre.y).as_vec2();
        view.center() + Vec2::new(from_centre.x, from_centre.y)
    }

    /// The part of the plan in a view of `size`.
    pub(crate) fn seen(self, size: Vec2) -> Bounds {
        let half = DVec2::new(f64::from(size.x), f64::from(size.y)) / (2.0 * self.scale);
        let corners = [self.centre - half, self.centre + half];
        Bounds::around(corners).unwrap_or_else(|| Bounds::at(self.centre))
    }

    /// How far two points of the plan are apart that are `points` apart on the screen.
    pub(crate) fn reach(self, points: f32) -> f64 {
        f64::from(points) / self.scale
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn view() -> Rect {
        Rect::from_min_size(Pos2::new(40.0, 80.0), Vec2::new(800.0, 600.0))
    }

    proptest! {
        #[test]
        fn the_plan_under_the_pointer_stays_there(
            x in 40.0_f32..840.0, y in 80.0_f32..680.0, factor in 0.2..5.0,
            left in -9_000.0..9_000.0, up in -9_000.0..9_000.0,
        ) {
            let camera = Camera { centre: DVec2::new(left, up), scale: 1.5 };
            let at = Pos2::new(x, y);
            let before = camera.to_plan(at, view());
            let after = camera.zoomed_at(factor, at, view()).to_plan(at, view());
            prop_assert!(before.distance(after) < 1e-6);
            prop_assert!(camera.to_screen(before, view()).distance(at) < 1e-2);
        }

        #[test]
        fn the_whole_layout_fits(
            width in 1.0..50_000.0, height in 1.0..50_000.0, left in -5_000.0..5_000.0,
        ) {
            let corners = [DVec2::new(left, 0.0), DVec2::new(left + width, height)];
            let bounds = Bounds::around(corners).unwrap();
            let camera = Camera::fitting(bounds, view().size());
            for corner in corners {
                prop_assert!(view().contains(camera.to_screen(corner, view())));
            }
        }
    }

    #[test]
    fn up_on_the_plan_is_up_on_the_screen() {
        let camera = Camera::default();
        let above = camera.to_screen(DVec2::new(0.0, 10.0), view());
        assert_eq!(above, view().center() - Vec2::new(0.0, 10.0));
    }

    #[test]
    fn pushing_the_plan_moves_what_is_seen() {
        let camera = Camera::default();
        let point = DVec2::new(3.0, 4.0);
        let pushed = camera.panned(Vec2::new(10.0, -20.0));
        let moved = pushed.to_screen(point, view()) - camera.to_screen(point, view());
        assert_eq!(moved, Vec2::new(10.0, -20.0));
    }

    #[test]
    fn revealing_moves_no_further_than_needed() {
        let camera = Camera::default();
        let size = view().size();
        let inside = Bounds::at(DVec2::new(399.0, 0.0));
        assert_eq!(camera.revealing(inside, size), camera);
        let outside = Bounds::at(DVec2::new(410.0, -305.0));
        assert_eq!(
            camera.revealing(outside, size).centre,
            DVec2::new(10.0, -5.0)
        );
    }

    #[test]
    fn the_scale_stays_within_its_limits() {
        let mut camera = Camera::default();
        for _ in 0..100 {
            camera = camera.zoomed(Zoom::In, None, view().size());
        }
        assert!((camera.scale - SCALES.1).abs() < f64::EPSILON);
        for _ in 0..200 {
            camera = camera.zoomed(Zoom::Out, None, view().size());
        }
        assert!((camera.scale - SCALES.0).abs() < f64::EPSILON);
    }
}
