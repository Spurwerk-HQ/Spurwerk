// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An area of pixels on which shapes are filled with smooth edges.

use glam::DVec2;
use kurbo::BezPath;
use kurbo::PathEl;
use kurbo::Shape as _;
use spwk_theme::api::Colour;

/// How far in pixels a polyline may be from the curve that it stands for.
const TOLERANCE: f64 = 0.02;

/// The bytes for red, green and blue.
type Pixel = [u8; 3];

/// Opaque pixels in rows from the top.
pub(crate) struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<Pixel>,
    /// Used again for every shape.
    cover: Cover,
}

impl Canvas {
    pub(crate) fn new(width: usize, height: usize, ground: Colour) -> Self {
        Self {
            width,
            height,
            pixels: vec![channels(ground); width * height],
            cover: Cover::default(),
        }
    }

    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.pixels.into_flattened()
    }

    /// Fills the inside of `shape`, whose coordinates are pixels from the top left corner.
    ///
    /// Outlines that overlap in the same direction are one area.
    pub(crate) fn fill(&mut self, shape: &BezPath, colour: Colour) {
        let bounds = shape.bounding_box();
        let columns = pixels_between(bounds.x0, bounds.x1, self.width);
        let rows = pixels_between(bounds.y0, bounds.y1, self.height);
        if columns.is_empty() || rows.is_empty() {
            return;
        }
        let corner = DVec2::new(as_position(columns.start), as_position(rows.start));
        self.cover.clear(columns.len(), rows.len());
        let mut start = DVec2::ZERO;
        let mut at = DVec2::ZERO;
        kurbo::flatten(shape, TOLERANCE, |element| match element {
            PathEl::MoveTo(point) => {
                start = DVec2::new(point.x, point.y) - corner;
                at = start;
            }
            PathEl::LineTo(point) => {
                let end = DVec2::new(point.x, point.y) - corner;
                self.cover.edge(at, end);
                at = end;
            }
            PathEl::ClosePath => {
                self.cover.edge(at, start);
                at = start;
            }
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
        });
        let ink = channels(colour);
        let canvas_rows = self.pixels.chunks_exact_mut(self.width);
        let canvas_rows = canvas_rows.skip(rows.start);
        for (pixels, edges) in canvas_rows.zip(self.cover.rows()) {
            let mut sum = 0.0;
            for (pixel, edge) in pixels.iter_mut().skip(columns.start).zip(edges) {
                sum += edge;
                blend(pixel, ink, sum.abs().min(1.0));
            }
        }
    }
}

const fn channels(colour: Colour) -> Pixel {
    [colour.red, colour.green, colour.blue]
}

fn blend(pixel: &mut Pixel, ink: Pixel, share: f32) {
    for (ground, ink) in pixel.iter_mut().zip(ink) {
        let mixed = f32::from(*ground) + (f32::from(ink) - f32::from(*ground)) * share;
        *ground = as_channel(mixed);
    }
}

/// The pixels that the space between two positions touches, of `count` in all.
fn pixels_between(from: f64, to: f64, count: usize) -> std::ops::Range<usize> {
    as_index(from.floor()).min(count)..as_index(to.ceil()).min(count)
}

/// How much of each pixel a shape covers.
///
/// Each edge adds to the pixels of its rows how the covered share changes there against the pixel
/// to the left, so that the sum along a row is the share itself.
#[derive(Default)]
struct Cover {
    /// One more than the pixels in a row, for what the last pixel passes on.
    stride: usize,
    changes: Vec<f32>,
}

impl Cover {
    fn clear(&mut self, width: usize, height: usize) {
        self.stride = width + 1;
        self.changes.clear();
        self.changes.resize(self.stride * height, 0.0);
    }

    fn rows(&self) -> impl Iterator<Item = &[f32]> {
        let width = self.stride.saturating_sub(1);
        let rows = self.changes.chunks_exact(self.stride);
        rows.map(move |row| row.split_at(width).0)
    }

    fn edge(&mut self, from: DVec2, to: DVec2) {
        let (direction, top, bottom) = if from.y < to.y {
            (1.0, from, to)
        } else {
            (-1.0, to, from)
        };
        let slope = (bottom.x - top.x) / (bottom.y - top.y);
        if !slope.is_finite() {
            return;
        }
        let first = as_index(top.y.floor());
        let count = as_index(bottom.y.ceil()).saturating_sub(first);
        let rows = self.changes.chunks_exact_mut(self.stride);
        for (index, row) in rows.enumerate().skip(first).take(count) {
            let upper = as_position(index).max(top.y);
            let lower = as_position(index + 1).min(bottom.y);
            let at = |y: f64| top.x + (y - top.y) * slope;
            change_row(row, at(upper), at(lower), direction * (lower - upper));
        }
    }
}

/// Adds an edge that goes through a row from the column position `one` to `other` and has
/// `height` there, counted downwards.
fn change_row(row: &mut [f32], one: f64, other: f64, height: f64) {
    let last = as_position(row.len().saturating_sub(1));
    let left = one.min(other).clamp(0.0, last);
    let right = one.max(other).clamp(0.0, last);
    let width = right - left;
    let first = as_index(left.floor());
    let count = as_index(right.floor()) - first + 1;
    for column in first..first + count {
        let position = as_position(column);
        let (from, to) = (left.max(position), right.min(position + 1.0));
        let share = if width > 0.0 {
            height * (to - from) / width
        } else {
            height
        };
        let passed_on = share * (f64::midpoint(from, to) - position);
        if let Some(change) = row.get_mut(column) {
            *change += as_share(share - passed_on);
        }
        if let Some(change) = row.get_mut(column + 1) {
            *change += as_share(passed_on);
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a cast ends at the limits of the type, and a position before the first pixel is 0"
)]
const fn as_index(position: f64) -> usize {
    position as usize
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a picture has far fewer pixels than the type counts exactly"
)]
const fn as_position(index: usize) -> f64 {
    index as f64
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a share between -1 and 1 needs no more digits"
)]
const fn as_share(share: f64) -> f32 {
    share as f32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a mixture of two bytes is between them"
)]
fn as_channel(value: f32) -> u8 {
    value.round() as u8
}

#[cfg(test)]
mod tests {
    use kurbo::Affine;
    use kurbo::Circle;
    use kurbo::Rect;
    use proptest::prelude::*;

    use super::*;

    const SIZE: usize = 20;
    const BLACK: Colour = Colour::opaque(0, 0, 0);
    const WHITE: Colour = Colour::opaque(255, 255, 255);

    /// How dark each pixel is after `shape` was filled, from 0 to 1.
    fn filled(shape: &BezPath) -> Vec<f64> {
        let mut canvas = Canvas::new(SIZE, SIZE, WHITE);
        canvas.fill(shape, BLACK);
        let red = canvas.pixels.iter().map(|[red, ..]| f64::from(*red));
        red.map(|red| 1.0 - red / 255.0).collect()
    }

    fn area(shape: &BezPath) -> f64 {
        filled(shape).iter().sum()
    }

    fn square(from: f64, to: f64) -> BezPath {
        Rect::new(from, from, to, to).to_path(TOLERANCE)
    }

    #[test]
    fn a_pixel_is_as_dark_as_its_covered_share() {
        let dark = filled(&square(2.5, 4.0));
        for (column, row, share) in [
            (2, 2, 0.25),
            (3, 2, 0.5),
            (2, 3, 0.5),
            (3, 3, 1.0),
            (4, 3, 0.0),
            (1, 3, 0.0),
        ] {
            let found = dark[row * SIZE + column];
            assert!((found - share).abs() < 0.01, "{column} {row}: {found}");
        }
    }

    #[test]
    fn what_overlaps_is_filled_once_and_a_hole_stays_open() {
        let mut twice = square(2.0, 8.0);
        twice.extend(square(4.0, 10.0));
        assert!((area(&twice) - 56.0).abs() < 0.1);
        let mut ring = square(2.0, 8.0);
        ring.extend(square(4.0, 6.0).reverse_subpaths());
        assert!((area(&ring) - 32.0).abs() < 0.1);
    }

    #[test]
    fn what_lies_outside_is_cut_off() {
        assert!((area(&square(-5.0, 5.0)) - 25.0).abs() < 0.1);
        assert!((area(&square(15.0, 90.0)) - 25.0).abs() < 0.1);
        assert!(area(&square(30.0, 90.0)).abs() < 0.1);
        assert!(area(&square(-9.0, -3.0)).abs() < 0.1);
    }

    proptest! {
        #[test]
        fn a_shape_keeps_its_area_wherever_it_is(
            x in 6.0..14.0,
            y in 6.0..14.0,
            radius in 1.0..5.5,
            angle in 0.0..3.0,
        ) {
            let circle = Circle::new((x, y), radius).to_path(0.01);
            let found = area(&circle);
            prop_assert!((found - circle.area().abs()).abs() < 0.6, "{found}");
            let turned = Affine::rotate_about(angle, (x, y));
            let half = radius / 2.0;
            let square = Rect::new(x - half, y - half, x + half, y + half);
            let square = turned * square.to_path(0.01);
            let found = area(&square);
            prop_assert!((found - radius * radius).abs() < 0.3, "{found}");
        }
    }
}
