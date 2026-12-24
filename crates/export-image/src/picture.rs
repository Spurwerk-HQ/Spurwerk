// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A page as a picture.

use glam::DVec2;
use kurbo::Affine;
use kurbo::BezPath;
use kurbo::Cap;
use kurbo::Join;
use kurbo::Point;
use kurbo::Stroke;
use kurbo::StrokeOpts;
use spwk_document::api::LineKind;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document_layout::api::Line;
use spwk_document_layout::api::Mark;
use spwk_document_layout::api::Page;
use spwk_theme::api::PRINT_DASH;
use spwk_theme::api::PrintColour;

use crate::canvas::Canvas;
use crate::glyphs;
use crate::glyphs::MissingGlyph;

/// 300 pixels per inch, at which print looks sharp.
const PIXELS_PER_METRE: u32 = 11_811;
/// The most pixels of a picture, which every common viewer opens; larger paper gets fewer pixels
/// per metre.
const MAX_PIXELS: f64 = 40_000_000.0;
const MILLIMETRES_PER_METRE: f64 = 1_000.0;
/// How far in millimetres the edge of a line may be from its exact place.
const TOLERANCE: f64 = 0.005;

/// Pixels in rows from the top, each with a byte for red, green and blue.
pub(crate) struct Picture {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels_per_metre: u32,
    pub(crate) pixels: Vec<u8>,
}

/// Draws `page` of `size` millimetres.
pub(crate) fn draw(page: &Page, size: DVec2) -> Result<Picture, MissingGlyph> {
    let pixels_per_metre = resolution(size);
    let scale = f64::from(pixels_per_metre) / MILLIMETRES_PER_METRE;
    let [width, height] = (size * scale).to_array().map(pixels);
    let paper = PrintColour::Paper.colour();
    let mut canvas = Canvas::new(width as usize, height as usize, paper);
    for item in &page.items {
        let (mut shape, colour) = match &item.mark {
            Mark::Text(run) => (glyphs::outline(run)?, run.colour),
            Mark::Line(line) => (outline(line), line.colour),
            Mark::Picture(_) => continue,
        };
        shape.apply_affine(Affine::scale(scale));
        canvas.fill(&shape, colour);
    }
    Ok(Picture {
        width,
        height,
        pixels_per_metre,
        pixels: canvas.into_bytes(),
    })
}

/// The pixels per metre of a page of `size` millimetres.
fn resolution(size: DVec2) -> u32 {
    let metres = size / MILLIMETRES_PER_METRE;
    let most = (MAX_PIXELS / metres.element_product()).sqrt();
    pixels(most.floor()).min(PIXELS_PER_METRE)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a cast ends at the limits of the type"
)]
fn pixels(count: f64) -> u32 {
    count.round() as u32
}

/// The area that `line` covers.
fn outline(line: &Line) -> BezPath {
    let width = line.weight.millimetres();
    let mut style = Stroke::new(width)
        .with_caps(Cap::Butt)
        .with_join(Join::Round);
    if line.kind == LineKind::Dashed {
        style = style.with_dashes(0.0, PRINT_DASH.map(|share| share * width));
    }
    kurbo::stroke(
        course(&line.path),
        &style,
        &StrokeOpts::default(),
        TOLERANCE,
    )
}

fn course(path: &Path) -> BezPath {
    let mut course = BezPath::new();
    course.move_to(point(path.start));
    for segment in &path.segments {
        match segment {
            Segment::Line(end) => course.line_to(point(*end)),
            Segment::Cubic(controls) => {
                let [first, second, end] = controls.map(point);
                course.curve_to(first, second, end);
            }
        }
    }
    course
}

const fn point(at: DVec2) -> Point {
    Point::new(at.x, at.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_paper_gets_fewer_pixels_per_metre() {
        assert_eq!(resolution(DVec2::new(210.0, 297.0)), PIXELS_PER_METRE);
        let largest = DVec2::new(594.0, 841.0);
        let found = resolution(largest);
        assert!((8_000..PIXELS_PER_METRE).contains(&found), "{found}");
        let count = (largest * f64::from(found) / MILLIMETRES_PER_METRE).element_product();
        assert!(count <= MAX_PIXELS, "{count}");
    }
}
