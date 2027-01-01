// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A page as it will be printed (R-UI-7, design system 17 §4).

use eframe::egui::Align2;
use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::TextureId;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Role;
use eframe::egui::emath::Rot2;
use eframe::egui::emath::TSTransform;
use eframe::egui::epaint::CubicBezierShape;
use eframe::egui::epaint::TextShape;
use glam::DVec2;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document_layout::api::FilledArea;
use spwk_document_layout::api::Layout;
use spwk_document_layout::api::Line;
use spwk_document_layout::api::Mark;
use spwk_document_layout::api::Owner;
use spwk_document_layout::api::Page;
use spwk_document_layout::api::PlacedPicture;
use spwk_document_layout::api::Role as ElementRole;
use spwk_document_layout::api::TextRun;
use spwk_document_layout::api::Window;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::PrintColour;
use spwk_theme::api::PrintLine;
use spwk_ui_canvas::api::AreaMesh;
use spwk_ui_canvas::api::dashes;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::print_font;
use spwk_ui_kit::api::screen_colour;

use crate::export_dialog::PreviewImages;

/// The most dashes of a line; one that would need more is solid.
const MOST_DASHES: usize = 20_000;

const WHOLE_TEXTURE: Rect = Rect {
    min: Pos2::ZERO,
    max: Pos2::new(1.0, 1.0),
};

/// Draws `page` of `layout` with `images`, called `name`, as large as it fits into `size`.
pub(crate) fn show(
    ui: &mut Ui,
    kit: &Kit,
    name: &str,
    (layout, page, images): (&Layout, &Page, &PreviewImages),
    size: Vec2,
) {
    let (place, response) = ui.allocate_exact_size(size, Sense::empty());
    let page_size = screen(layout.page_size);
    let zoom = (size / page_size).min_elem();
    let paper = Align2::CENTER_CENTER.align_size_within_rect(page_size * zoom, place);
    let alternatives = alternatives(layout, page);
    ui.accesskit_node_builder(response.id, |node| {
        node.set_role(Role::GraphicsDocument);
        node.set_label(name);
        if !alternatives.is_empty() {
            node.set_description(alternatives);
        }
    });
    let painter = ui.painter_at(paper);
    painter.rect_filled(paper, 0.0, screen_colour(page.palette.paper));
    let sheet = Sheet {
        painter: &painter,
        frame: screen_colour(page.palette.secondary),
        place: TSTransform::new(paper.min.to_vec2(), zoom),
    };
    for item in &page.items {
        let window = item
            .window
            .map(|window| painter.with_clip_rect(sheet.window(window)));
        let sheet = Sheet {
            painter: window.as_ref().unwrap_or(&painter),
            ..sheet
        };
        match &item.mark {
            Mark::Text(run) => sheet.text(run),
            Mark::Line(line) => sheet.line(line),
            Mark::Area(area) => sheet.area(area),
            Mark::Picture(placed) => {
                sheet.picture(placed, images.texture(placed.picture.attachment.hash()));
            }
        }
    }
    let border = kit.stroke(LengthToken::StrokeControl, ColourToken::BorderControl);
    painter.rect_stroke(paper, 0.0, border, StrokeKind::Inside);
}

/// What someone hears who does not see the figures of `page`.
fn alternatives(layout: &Layout, page: &Page) -> String {
    let owners = page.items.chunk_by(|one, other| one.owner == other.owner);
    let owners = owners.filter_map(|items| items.first());
    let figures = owners.filter_map(|item| {
        let Owner::Element(element) = item.owner else {
            return None;
        };
        let role = &layout.elements.get(element.index())?.role;
        let ElementRole::Figure { alternative, .. } = role else {
            return None;
        };
        Some(alternative.as_str())
    });
    figures.collect::<Vec<_>>().join(" ")
}

/// Where marks in millimetres are drawn on the screen.
#[derive(Clone, Copy)]
struct Sheet<'a> {
    painter: &'a Painter,
    frame: Color32,
    place: TSTransform,
}

impl Sheet<'_> {
    fn at(&self, point: DVec2) -> Pos2 {
        self.place * screen(point).to_pos2()
    }

    fn length(&self, millimetres: f64) -> f32 {
        screen(DVec2::splat(millimetres)).x * self.place.scaling
    }

    /// What is seen of `window` on the paper.
    fn window(&self, window: Window) -> Rect {
        let area = Rect::from_two_pos(self.at(window.at), self.at(window.at + window.size));
        area.intersect(self.painter.clip_rect())
    }

    fn text(&self, run: &TextRun) {
        let font = print_font(run.style, self.length(run.size));
        let colour = screen_colour(run.colour);
        let galley = self.painter.layout_no_wrap(run.text.clone(), font, colour);
        let row = galley.rows.first();
        let baseline = row.and_then(|row| Some(row.pos.y + row.glyphs.first()?.pos.y));
        let above = Vec2::Y * baseline.unwrap_or_default();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the screen has no finer angles"
        )]
        let angle = -run.turn.radians() as f32;
        let corner = self.at(run.at) - Rot2::from_angle(angle) * above;
        let words = TextShape::new(corner, galley, colour).with_angle(angle);
        self.painter.add(words);
    }

    fn line(&self, line: &Line) {
        let points = self.course(&line.path);
        let stroke = Stroke::new(self.length(line.width), screen_colour(line.colour));
        let pattern = line.pattern.dashes().iter();
        let pattern: Vec<_> = pattern
            .map(|share| self.length(share * line.width))
            .collect();
        let view = self.painter.clip_rect();
        let seen = (!pattern.is_empty())
            .then(|| dashes(&points, &pattern, view, MOST_DASHES))
            .flatten();
        let Some(seen) = seen else {
            self.painter.add(Shape::line(points, stroke));
            return;
        };
        let seen = seen.into_iter();
        self.painter
            .extend(seen.map(|dash| Shape::line(dash.to_vec(), stroke)));
    }

    fn area(&self, area: &FilledArea) {
        let edge = self.course(&area.edge).into_iter();
        let edge: Vec<_> = edge
            .map(|point| DVec2::from_array([point.x, point.y].map(f64::from)))
            .collect();
        let filled = AreaMesh::within(&edge);
        let on_screen = |point: DVec2| screen(point).to_pos2();
        self.painter
            .add(filled.shape(screen_colour(area.colour), on_screen));
    }

    /// An image, or its frame in place of one that is not decoded.
    fn picture(&self, placed: &PlacedPicture, texture: Option<TextureId>) {
        let end = placed.at + placed.picture.size;
        let place = Rect::from_two_pos(self.at(placed.at), self.at(end));
        if let Some(texture) = texture {
            // The white of the paper leaves the colours of an image as they are.
            let paper = screen_colour(PrintColour::Paper.colour());
            self.painter.image(texture, place, WHOLE_TEXTURE, paper);
            return;
        }
        let width = self.length(PrintLine::Fine.millimetres());
        let stroke = Stroke::new(width, self.frame);
        self.painter
            .rect_stroke(place, 0.0, stroke, StrokeKind::Inside);
    }

    fn course(&self, path: &Path) -> Vec<Pos2> {
        let mut points = vec![self.at(path.start)];
        for segment in &path.segments {
            match segment {
                Segment::Line(end) => points.push(self.at(*end)),
                Segment::Cubic(controls) => {
                    let [first, second, end] = controls.map(|point| self.at(point));
                    let start = points.last().copied().unwrap_or(first);
                    let curve = CubicBezierShape::from_points_stroke(
                        [start, first, second, end],
                        false,
                        Color32::TRANSPARENT,
                        Stroke::NONE,
                    );
                    points.extend(curve.flatten(None).into_iter().skip(1));
                }
            }
        }
        points
    }
}

fn screen(millimetres: DVec2) -> Vec2 {
    let [x, y] = millimetres.as_vec2().to_array();
    Vec2::new(x, y)
}
