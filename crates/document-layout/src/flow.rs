// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sets blocks below one another and begins a new page where one is full.

use glam::DVec2;
use spwk_document::api::Alternative;
use spwk_document::api::Anchor;
use spwk_document::api::Block;
use spwk_document::api::Drawing;
use spwk_document::api::Figure;
use spwk_document::api::LEGEND_COLUMN;
use spwk_document::api::LEGEND_ROW;
use spwk_document::api::LEGEND_SAMPLE;
use spwk_document::api::LegendEntry;
use spwk_document::api::List;
use spwk_document::api::ListKind;
use spwk_document::api::PageFormat;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document::api::Shape;
use spwk_theme::api::PrintColour;
use spwk_theme::api::PrintText;

use crate::element::Element;
use crate::element::ElementId;
use crate::element::Role;
use crate::font;
use crate::font::Fonts;
use crate::layout;
use crate::layout::Artifact;
use crate::layout::Item;
use crate::layout::LayoutError;
use crate::layout::Line;
use crate::layout::Mark;
use crate::layout::Owner;
use crate::layout::Page;
use crate::layout::TextRun;
use crate::wording::Wording;

/// The space between two blocks in millimetres.
const BLOCK_GAP: f64 = 3.0;
/// The space for the number or the mark of an item of a list in millimetres.
const LABEL_WIDTH: f64 = 7.0;
/// The space between a sample in a legend and its meaning in millimetres.
const LEGEND_GAP: f64 = 2.0;
/// Lines of text that stay below a heading on its page.
const LINES_BELOW_HEADING: f64 = 2.0;
/// Rounding must not send a figure that just fits to the next page.
const TOLERANCE: f64 = 1e-6;

/// The page that is being filled, with those before it.
pub(crate) struct Flow<'a> {
    pub(crate) fonts: &'a Fonts,
    pub(crate) wording: &'a Wording<'a>,
    format: PageFormat,
    pages: Vec<Page>,
    page: Page,
    /// How much of the page is used in millimetres.
    used: f64,
    elements: Vec<Element>,
    /// The element that new ones lie in.
    parent: ElementId,
    level: u16,
}

impl<'a> Flow<'a> {
    pub(crate) fn new(format: PageFormat, fonts: &'a Fonts, wording: &'a Wording<'a>) -> Self {
        Self {
            fonts,
            wording,
            format,
            pages: Vec::new(),
            page: Page::default(),
            used: 0.0,
            elements: vec![Element {
                role: Role::Document,
                parent: None,
            }],
            parent: ElementId::ROOT,
            level: 1,
        }
    }

    pub(crate) fn finish(mut self) -> (Vec<Page>, Vec<Element>) {
        self.pages.push(self.page);
        (self.pages, self.elements)
    }

    pub(crate) fn title(&mut self, title: &str) {
        self.heading(title, PrintText::Title);
    }

    pub(crate) fn blocks(&mut self, blocks: &[Block]) -> Result<(), LayoutError> {
        for block in blocks {
            match block {
                Block::Section(section) => {
                    self.level += 1;
                    let heading = self.wording.words(&section.heading);
                    self.heading(&heading, PrintText::Heading);
                    self.blocks(&section.blocks)?;
                    self.level -= 1;
                }
                Block::Paragraph(text) => {
                    let text = self.wording.words(text);
                    let paragraph = self.element(Role::Paragraph);
                    self.lines(&text, PrintText::Body, paragraph, 0.0);
                    self.used += BLOCK_GAP;
                }
                Block::List(list) => self.list(list),
                Block::Table(table) => self.table(table),
                Block::Figure(figure) => self.figure(figure)?,
                Block::Legend(entries) => self.legend(entries),
            }
        }
        Ok(())
    }

    /// Adds an element in the current one.
    pub(crate) fn element(&mut self, role: Role) -> ElementId {
        let id = ElementId(self.elements.len());
        self.elements.push(Element {
            role,
            parent: Some(self.parent),
        });
        id
    }

    /// Adds an element, and to it what `content` adds.
    pub(crate) fn within(&mut self, role: Role, content: impl FnOnce(&mut Self, ElementId)) {
        let id = self.element(role);
        let outer = std::mem::replace(&mut self.parent, id);
        content(self, id);
        self.parent = outer;
    }

    pub(crate) fn width(&self) -> f64 {
        self.format.content_size().x
    }

    /// Begins a new page unless `height` millimetres are free or the page is empty.
    pub(crate) fn make_room(&mut self, height: f64) -> Room {
        let is_full = self.used + height > self.format.content_size().y + TOLERANCE;
        if !is_full || self.used == 0.0 {
            return Room::SamePage;
        }
        self.pages.push(std::mem::take(&mut self.page));
        self.used = 0.0;
        Room::NewPage
    }

    pub(crate) fn skip(&mut self, height: f64) {
        self.used += height;
    }

    pub(crate) fn end_block(&mut self) {
        self.skip(BLOCK_GAP);
    }

    /// The place `x` millimetres from the left margin at the height that is reached.
    fn place(&self, x: f64) -> DVec2 {
        DVec2::splat(self.format.margin().millimetres()) + DVec2::new(x, self.used)
    }

    /// Writes one line of text whose left end is `x` millimetres from the margin.
    pub(crate) fn write(&mut self, text: String, style: PrintText, x: f64, owner: Owner) {
        if text.is_empty() {
            return;
        }
        let at = self.place(x) + DVec2::Y * font::baseline(style);
        let run = TextRun::new(at, text, style, PrintColour::Ink.colour());
        self.draw(owner, Mark::Text(run));
    }

    /// Draws a fine line over the width of the content.
    pub(crate) fn rule(&mut self) {
        let end = self.place(self.width());
        let path = Path {
            start: self.place(0.0),
            segments: vec![Segment::Line(end)],
        };
        let line = Line {
            path,
            weight: spwk_theme::api::PrintLine::Fine,
            colour: PrintColour::InkSecondary.colour(),
            kind: spwk_document::api::LineKind::Solid,
        };
        self.draw(Owner::Artifact(Artifact::Layout), Mark::Line(line));
    }

    fn draw(&mut self, owner: Owner, mark: Mark) {
        self.page.items.push(Item { owner, mark });
    }

    fn heading(&mut self, text: &str, style: PrintText) {
        let below = LINES_BELOW_HEADING * font::line_height(PrintText::Body);
        self.make_room(font::line_height(style) + below);
        let heading = self.element(Role::Heading(self.level));
        self.lines(text, style, heading, 0.0);
        self.end_block();
    }

    /// Writes `text` over as many lines as it needs, `x` millimetres from the margin.
    fn lines(&mut self, text: &str, style: PrintText, element: ElementId, x: f64) {
        for line in self.fonts.lines(text, style, self.width() - x) {
            self.make_room(font::line_height(style));
            self.write(line, style, x, Owner::Element(element));
            self.skip(font::line_height(style));
        }
    }

    fn list(&mut self, list: &List) {
        self.within(Role::List(list.kind), |flow, _| {
            for (index, item) in list.items.iter().enumerate() {
                let label = match list.kind {
                    ListKind::Numbered => format!("{}.", index + 1),
                    ListKind::Marked => "•".to_owned(),
                };
                let text = flow.wording.words(item);
                flow.within(Role::ListItem, |flow, _| {
                    flow.make_room(font::line_height(PrintText::Body));
                    let owner = Owner::Element(flow.element(Role::ListLabel));
                    flow.write(label, PrintText::Body, 0.0, owner);
                    let body = flow.element(Role::ListBody);
                    flow.lines(&text, PrintText::Body, body, LABEL_WIDTH);
                });
            }
        });
        self.end_block();
    }

    fn figure(&mut self, figure: &Figure) -> Result<(), LayoutError> {
        let size = figure.drawing.size;
        let room = self.format.content_size() + DVec2::splat(TOLERANCE);
        if !size.cmple(room).all() {
            return Err(LayoutError::FigureTooLarge);
        }
        self.make_room(size.y);
        let at = self.place(0.0);
        let alternative = match &figure.alternative {
            Alternative::Text(text) => Some(self.wording.words(text)),
            Alternative::Missing => Some(String::new()),
            Alternative::Decorative => None,
        };
        let owner = alternative.map_or(Owner::Artifact(Artifact::Layout), |alternative| {
            let role = Role::Figure {
                alternative,
                at,
                size,
            };
            Owner::Element(self.element(role))
        });
        self.draw_all(&figure.drawing, at, owner);
        self.skip(size.y);
        self.end_block();
        Ok(())
    }

    /// Rows of samples, each with its meaning beside it.
    fn legend(&mut self, entries: &[LegendEntry]) {
        const STYLE: PrintText = PrintText::Label;
        let width = LEGEND_COLUMN.millimetres() - LEGEND_SAMPLE.x - 2.0 * LEGEND_GAP;
        let row_height = LEGEND_ROW.millimetres();
        self.within(Role::List(ListKind::Marked), |flow, _| {
            for row in entries.chunks(flow.format.legend_columns()) {
                flow.make_room(row_height);
                let mut x = 0.0;
                for entry in row {
                    let words = flow.wording.words(&entry.meaning);
                    let text = flow.fonts.cut(&words, STYLE, width);
                    let above = (row_height - LEGEND_SAMPLE.y) / 2.0;
                    let at = flow.place(x) + DVec2::Y * above;
                    flow.draw_all(&entry.sample, at, Owner::Artifact(Artifact::Layout));
                    flow.within(Role::ListItem, |flow, _| {
                        let owner = Owner::Element(flow.element(Role::ListBody));
                        flow.write(text, STYLE, x + LEGEND_SAMPLE.x + LEGEND_GAP, owner);
                    });
                    x += LEGEND_COLUMN.millimetres();
                }
                flow.skip(row_height);
            }
        });
        self.end_block();
    }

    fn draw_all(&mut self, drawing: &Drawing, at: DVec2, owner: Owner) {
        for shape in &drawing.shapes {
            let mark = self.shape(shape, at);
            self.draw(owner, mark);
        }
    }

    /// A shape of a drawing whose corner lies `at` this place.
    fn shape(&self, shape: &Shape, at: DVec2) -> Mark {
        match shape {
            Shape::Stroke(stroke) => {
                let segments = stroke.path.segments.iter().map(|segment| match *segment {
                    Segment::Line(end) => Segment::Line(at + end),
                    Segment::Cubic(points) => Segment::Cubic(points.map(|point| at + point)),
                });
                Mark::Line(Line {
                    path: Path {
                        start: at + stroke.path.start,
                        segments: segments.collect(),
                    },
                    weight: layout::weight(stroke.weight),
                    colour: layout::colour(stroke.ink),
                    kind: stroke.kind,
                })
            }
            Shape::Label(label) => {
                let style = PrintText::Label;
                let words = self.wording.words(&label.text);
                let text = self.fonts.drawable(&words, style);
                let before = match label.anchor {
                    Anchor::Left => 0.0,
                    Anchor::Middle => 0.5,
                    Anchor::Right => 1.0,
                };
                let size = label.size.millimetres();
                let zoom = size / font::size(style);
                let before = before * zoom * self.fonts.width(&text, style);
                let along = DVec2::from_angle(-label.turn.radians());
                Mark::Text(TextRun {
                    at: at + label.at - along * before,
                    text,
                    style,
                    size,
                    turn: label.turn,
                    colour: layout::colour(label.ink),
                })
            }
        }
    }
}

/// Whether what follows stands on a new page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Room {
    /// The page had room.
    SamePage,
    /// A new page begins.
    NewPage,
}
