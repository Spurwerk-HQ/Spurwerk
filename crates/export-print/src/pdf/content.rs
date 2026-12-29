// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The operators that draw a page.

use glam::DVec2;
use pdf_writer::Content;
use pdf_writer::Name;
use pdf_writer::Str;
use pdf_writer::types::ArtifactType;
use pdf_writer::types::LineJoinStyle;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document_layout::api::Artifact;
use spwk_document_layout::api::ElementId;
use spwk_document_layout::api::FilledArea;
use spwk_document_layout::api::Line;
use spwk_document_layout::api::Mark;
use spwk_document_layout::api::Owner;
use spwk_document_layout::api::Page;
use spwk_document_layout::api::PlacedPicture;
use spwk_document_layout::api::TextRun;
use spwk_document_layout::api::Window;
use spwk_theme::api::Colour;

use super::PdfError;
use super::font;
use super::font::FontSet;
use super::image;
use super::image::ImageSet;
use super::points;

const FULL_CHANNEL: f32 = 255.0;
/// Shares are written to a hundred-thousandth, a hundredth of a millimetre at the end of a metre.
const STEPS_PER_SHARE: f64 = 100_000.0;

/// What the pages of a document share.
#[derive(Default)]
pub(super) struct Resources {
    pub(super) fonts: FontSet,
    pub(super) images: ImageSet,
}

/// What a page shows.
#[derive(Debug)]
pub(super) struct PageContent {
    /// The operators, not compressed.
    pub(super) operators: Vec<u8>,
    /// The element that each piece of marked content belongs to, by its identifier.
    pub(super) owners: Vec<ElementId>,
}

/// Draws a page of the given size in millimetres and records its resources.
pub(super) fn draw(
    page: &Page,
    size: DVec2,
    resources: &mut Resources,
) -> Result<PageContent, PdfError> {
    let mut pen = Pen {
        content: Content::new(),
        height: size.y,
        resources,
    };
    pen.background(size, page.palette.paper);
    let mut owners = Vec::new();
    for items in page.items.chunk_by(|one, other| one.owner == other.owner) {
        let Some(first) = items.first() else {
            continue;
        };
        match first.owner {
            Owner::Element(element) => {
                let id = i32::try_from(owners.len()).map_err(|_too_many| PdfError::TooLarge)?;
                owners.push(element);
                let mut marked = pen
                    .content
                    .begin_marked_content_with_properties(Name(b"Span"));
                marked.properties().identify(id);
            }
            Owner::Artifact(artifact) => {
                let kind = match artifact {
                    Artifact::Pagination => ArtifactType::Pagination,
                    Artifact::Layout => ArtifactType::Layout,
                };
                let name = Name(b"Artifact");
                let mut marked = pen.content.begin_marked_content_with_properties(name);
                marked.properties().artifact().kind(kind);
            }
        }
        for items in items.chunk_by(|one, other| one.window == other.window) {
            let window = items.first().and_then(|item| item.window);
            if let Some(window) = window {
                pen.open(window);
            }
            for item in items {
                match &item.mark {
                    Mark::Text(run) => pen.text(run)?,
                    Mark::Line(line) => pen.line(line),
                    Mark::Area(area) => pen.area(area),
                    Mark::Picture(placed) => pen.picture(placed),
                }
            }
            if window.is_some() {
                pen.content.restore_state();
            }
        }
        pen.content.end_marked_content();
    }
    Ok(PageContent {
        operators: pen.content.finish().into_vec(),
        owners,
    })
}

/// Turns positions from the top left corner into those from the bottom left one.
struct Pen<'a> {
    content: Content,
    height: f64,
    resources: &'a mut Resources,
}

impl Pen<'_> {
    fn background(&mut self, size: DVec2, colour: Colour) {
        let [red, green, blue] = channels(colour);
        {
            let mut marked = self
                .content
                .begin_marked_content_with_properties(Name(b"Artifact"));
            marked.properties().artifact().kind(ArtifactType::Layout);
        }
        self.content
            .set_fill_rgb(red, green, blue)
            .rect(0.0, 0.0, points(size.x), points(size.y))
            .fill_nonzero()
            .end_marked_content();
    }

    fn place(&self, point: DVec2) -> [f32; 2] {
        [points(point.x), points(self.height - point.y)]
    }

    /// Hides what is drawn outside `window` until the state is restored.
    fn open(&mut self, window: Window) {
        let [x, y] = self.place(window.at + DVec2::Y * window.size.y);
        let [width, height] = window.size.to_array().map(points);
        self.content
            .save_state()
            .rect(x, y, width, height)
            .clip_nonzero()
            .end_path();
    }

    fn text(&mut self, run: &TextRun) -> Result<(), PdfError> {
        let (font, codes) = self.resources.fonts.encode(run.style, &run.text)?;
        let [red, green, blue] = channels(run.colour);
        let [x, y] = self.place(run.at);
        let (sine, cosine) = run.turn.radians().sin_cos();
        let [sine, cosine] = [sine, cosine].map(share);
        self.content
            .set_fill_rgb(red, green, blue)
            .begin_text()
            .set_font(Name(font::resource_name(font).as_bytes()), points(run.size))
            .set_text_matrix([cosine, sine, -sine, cosine, x, y])
            .show(Str(&codes))
            .end_text();
        Ok(())
    }

    fn picture(&mut self, placed: &PlacedPicture) {
        let PlacedPicture { at, picture } = placed;
        let image = self.resources.images.place(picture);
        let corner = self.place(*at + DVec2::Y * picture.size.y);
        let size = picture.size.to_array().map(points);
        let matrix = image::upright(picture.image.orientation);
        let [right, up, origin] = matrix.map(|point| [point[0] * size[0], point[1] * size[1]]);
        self.content
            .save_state()
            .transform([
                right[0],
                right[1],
                up[0],
                up[1],
                origin[0] + corner[0],
                origin[1] + corner[1],
            ])
            .x_object(Name(image::resource_name(image).as_bytes()))
            .restore_state();
    }

    fn line(&mut self, line: &Line) {
        let dashes = line.pattern.dashes().iter();
        let dashes = dashes.map(|share| points(share * line.width));
        let [red, green, blue] = channels(line.colour);
        self.content
            .set_stroke_rgb(red, green, blue)
            .set_line_width(points(line.width))
            .set_line_join(LineJoinStyle::RoundJoin)
            .set_dash_pattern(dashes, 0.0);
        self.course(&line.path);
        self.content.stroke();
    }

    fn area(&mut self, area: &FilledArea) {
        let [red, green, blue] = channels(area.colour);
        self.content.set_fill_rgb(red, green, blue);
        self.course(&area.edge);
        self.content.fill_nonzero();
    }

    fn course(&mut self, path: &Path) {
        let [x, y] = self.place(path.start);
        self.content.move_to(x, y);
        for segment in &path.segments {
            match *segment {
                Segment::Line(end) => {
                    let [x, y] = self.place(end);
                    self.content.line_to(x, y);
                }
                Segment::Cubic(controls) => {
                    let [[x1, y1], [x2, y2], [x3, y3]] = controls.map(|point| self.place(point));
                    self.content.cubic_to(x1, y1, x2, y2, x3, y3);
                }
            }
        }
    }
}

/// A share between -1 and 1 with the digits that a page needs.
fn share(value: f64) -> f32 {
    let steps = (value * STEPS_PER_SHARE).round();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a position on a page needs no more digits"
    )]
    let share = (steps / STEPS_PER_SHARE) as f32;
    share
}

fn channels(colour: Colour) -> [f32; 3] {
    [colour.red, colour.green, colour.blue].map(|channel| f32::from(channel) / FULL_CHANNEL)
}
