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
use spwk_document::api::PageFormat;
use spwk_document::api::Path;
use spwk_document::api::PixelDensity;
use spwk_document::api::Segment;
use spwk_document_layout::api::Line;
use spwk_document_layout::api::Mark;
use spwk_document_layout::api::Page;
use spwk_theme::api::PrintColour;

use crate::canvas::Canvas;
use crate::glyphs;
use crate::glyphs::MissingGlyph;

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

/// Draws `page` on paper of this `format`.
pub(crate) fn draw(
    page: &Page,
    format: PageFormat,
    density: PixelDensity,
) -> Result<Picture, MissingGlyph> {
    let pixels_per_metre = density.per_metre(format);
    let scale = f64::from(pixels_per_metre) / MILLIMETRES_PER_METRE;
    let [width, height] = density.size(format);
    let paper = PrintColour::Paper.colour();
    let mut canvas = Canvas::new(width as usize, height as usize, paper);
    for item in &page.items {
        let (mut shape, colour) = match &item.mark {
            Mark::Text(run) => (glyphs::outline(run)?, run.colour),
            Mark::Line(line) => (outline(line), line.colour),
            Mark::Area(area) => {
                let mut edge = course(&area.edge);
                edge.close_path();
                (edge, area.colour)
            }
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

/// The area that `line` covers.
fn outline(line: &Line) -> BezPath {
    let dashes = line.pattern.dashes().iter();
    let style = Stroke::new(line.width)
        .with_caps(Cap::Butt)
        .with_join(Join::Round)
        .with_dashes(0.0, dashes.map(|share| share * line.width));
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
