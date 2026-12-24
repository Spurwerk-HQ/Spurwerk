// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Draws the ruler and the protractor.

use eframe::egui::Shape;
use eframe::egui::Stroke;
use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::LengthUnit;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::marks::Marks;
use crate::measurement;

/// The steps in which the arc of the protractor is drawn, in radians.
const ARC_STEP: f64 = 0.05;

/// How the marks of a ruler follow each other.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Graduation {
    /// The distance between two marks in millimetres.
    step: f64,
    /// Every how many marks one is the longest; the one half-way between is longer too.
    per_long: i32,
}

impl Marks<'_> {
    fn measuring_stroke(&self) -> Stroke {
        self.kit
            .stroke(LengthToken::StrokeControl, ColourToken::TextSecondary)
    }

    fn line(&self, ends: [DVec2; 2]) {
        let ends = ends.map(|end| self.camera.to_screen(end, self.view));
        self.painter.line_segment(ends, self.measuring_stroke());
    }

    /// Dots at the points of a measurement.
    pub(crate) fn measured_points(&self, points: &[DVec2]) {
        let radius = self.kit.length(LengthToken::SizeHandle) / 2.0;
        let colour = self.kit.colour(ColourToken::SelectionIndicator);
        for point in points {
            let at = self.camera.to_screen(*point, self.view);
            self.painter.circle_filled(at, radius, colour);
        }
    }

    /// A line with marks at equal distances, which suit the unit.
    pub(crate) fn ruler(&self, ends: [DVec2; 2], unit: LengthUnit) {
        self.line(ends);
        let (start, length) = measurement::along(ends);
        let gap = self.camera.reach(self.kit.length(LengthToken::Space2));
        let Graduation { step, per_long } = graduation(unit, gap);
        let short = self.camera.reach(self.kit.length(LengthToken::Space1));
        let tangent = start.tangent();
        // Only the marks in view, however long the ruler is.
        let seen = self.camera.seen(self.view.size());
        let middle = (seen.centre() - start.position).dot(tangent);
        let reach = seen.size().length() / 2.0;
        let first = ((middle - reach).max(0.0) / step).ceil();
        let last = ((middle + reach).min(length.millimetres()) / step).floor();
        for mark in as_index(first)..=as_index(last) {
            let size = if mark % per_long == 0 {
                short * 3.0
            } else if mark % (per_long / 2) == 0 {
                short * 2.0
            } else {
                short
            };
            let at = start.position + tangent * (f64::from(mark) * step);
            self.line([at, at + start.left() * size]);
        }
    }

    /// The track that a measurement follows.
    pub(crate) fn followed(&self, curves: &[Curve]) {
        let stroke = self.kit.stroke(
            LengthToken::StrokeSelectionIndicator,
            ColourToken::SelectionIndicator,
        );
        for curve in curves {
            self.painter.add(Shape::line(self.along(curve), stroke));
        }
    }

    /// Two ways from a point with an arc between them.
    pub(crate) fn protractor(&self, at: DVec2, ways: [DVec2; 2]) {
        let [one, other] = ways;
        self.line([at, one]);
        self.line([at, other]);
        let angle = measurement::corner(at, ways).radians();
        let start = measurement::direction([at, one]).radians();
        let shorter = at.distance(one).min(at.distance(other));
        let most = self.camera.reach(self.kit.length(LengthToken::Space8));
        let radius = (shorter / 2.0).min(most);
        let steps = as_index((angle.abs() / ARC_STEP).ceil()).max(1);
        let points = (0..=steps).map(|step| {
            let way = start + angle * f64::from(step) / f64::from(steps);
            let point = at + DVec2::from_angle(way) * radius;
            self.camera.to_screen(point, self.view)
        });
        let arc = Shape::line(points.collect(), self.measuring_stroke());
        self.painter.add(arc);
    }
}

/// The finest graduation whose marks are at least `gap` millimetres apart: powers of ten of the
/// unit, and halves of halves of an inch for a unit that divides it so.
fn graduation(unit: LengthUnit, gap: f64) -> Graduation {
    let inch = Length::from_inches(1.0).millimetres();
    let base = match unit {
        // A ruler in centimetres is divided into millimetres.
        LengthUnit::Millimetres | LengthUnit::Centimetres => 1.0,
        LengthUnit::InchFractions if gap <= inch / 2.0 => {
            let marks_per_inch = (inch / gap).log2().floor().exp2();
            return Graduation {
                step: inch / marks_per_inch,
                per_long: as_index(marks_per_inch),
            };
        }
        LengthUnit::Inches | LengthUnit::InchFractions => inch,
    };
    Graduation {
        step: base * 10_f64.powf((gap / base).log10().ceil()),
        per_long: 10,
    }
}
#[expect(
    clippy::cast_possible_truncation,
    reason = "a cast ends at the limits of the type"
)]
const fn as_index(position: f64) -> i32 {
    position as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_suit_the_unit() {
        for (unit, gap, step, per_long) in [
            (LengthUnit::Millimetres, 0.7, 1.0, 10),
            (LengthUnit::Millimetres, 3.0, 10.0, 10),
            (LengthUnit::Millimetres, 0.02, 0.1, 10),
            (LengthUnit::Centimetres, 0.7, 1.0, 10),
            (LengthUnit::Inches, 3.0, 25.4, 10),
            (LengthUnit::Inches, 2.0, 2.54, 10),
            (LengthUnit::InchFractions, 3.0, 3.175, 8),
            (LengthUnit::InchFractions, 20.0, 25.4, 10),
        ] {
            let marks = graduation(unit, gap);
            assert!((marks.step - step).abs() < 1e-9, "{gap}: {marks:?}");
            assert_eq!(marks.per_long, per_long, "{gap}");
        }
    }
}
