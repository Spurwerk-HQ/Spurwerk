// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sets blocks below one another and begins a new page where one is full.

use glam::DVec2;
use spwk_document::api::Block;
use spwk_document::api::Document;
use spwk_document::api::LEGEND_COLUMN;
use spwk_document::api::LEGEND_ROW;
use spwk_document::api::LEGEND_SAMPLE;
use spwk_document::api::LegendEntry;
use spwk_document::api::LegendWidth;
use spwk_document::api::List;
use spwk_document::api::ListKind;
use spwk_document::api::PageFormat;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_theme::api::LinePattern;
use spwk_theme::api::PrintLine;
use spwk_theme::api::PrintPalette;
use spwk_theme::api::PrintText;

use crate::element::Element;
use crate::element::ElementId;
use crate::element::Role;
use crate::font;
use crate::font::Fonts;
use crate::layout::Artifact;
use crate::layout::Item;
use crate::layout::LayoutError;
use crate::layout::Line;
use crate::layout::Mark;
use crate::layout::Owner;
use crate::layout::Page;
use crate::layout::TextRun;
use crate::layout::Window;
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
pub(crate) const TOLERANCE: f64 = 1e-6;

/// The page that is being filled, with those before it.
pub(crate) struct Flow<'a> {
    pub(crate) fonts: &'a Fonts,
    pub(crate) wording: &'a Wording<'a>,
    format: PageFormat,
    margin: f64,
    pub(crate) content_size: DVec2,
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
    pub(crate) fn new(
        document: &Document,
        palette: PrintPalette,
        fonts: &'a Fonts,
        wording: &'a Wording<'a>,
    ) -> Self {
        Self {
            fonts,
            wording,
            format: document.page,
            margin: document.margin().millimetres(),
            content_size: document.content_size(),
            pages: Vec::new(),
            page: Page::new(palette),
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
        self.content_size.x
    }

    /// Begins a new page unless `height` millimetres are free or the page is empty.
    pub(crate) fn make_room(&mut self, height: f64) -> Room {
        let is_full = self.used + height > self.content_size.y + TOLERANCE;
        if !is_full || self.used == 0.0 {
            return Room::SamePage;
        }
        let next = Page::new(self.page.palette);
        self.pages.push(std::mem::replace(&mut self.page, next));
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
    pub(crate) fn place(&self, x: f64) -> DVec2 {
        DVec2::splat(self.margin) + DVec2::new(x, self.used)
    }

    /// Writes one line of text whose left end is `x` millimetres from the margin.
    pub(crate) fn write(&mut self, text: String, style: PrintText, x: f64, owner: Owner) {
        if text.is_empty() {
            return;
        }
        let at = self.place(x) + DVec2::Y * font::baseline(style);
        let run = TextRun::new(at, text, style, self.page.palette.ink);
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
            width: PrintLine::Fine.millimetres(),
            colour: self.page.palette.secondary,
            pattern: LinePattern::Solid,
        };
        self.draw(Owner::Artifact(Artifact::Layout), Mark::Line(line));
    }

    pub(crate) fn draw(&mut self, owner: Owner, mark: Mark) {
        self.page.items.push(Item {
            owner,
            mark,
            window: None,
        });
    }

    /// Draws what is seen of `mark` in `window`.
    pub(crate) fn draw_in(&mut self, window: Option<Window>, owner: Owner, mark: Mark) {
        self.page.items.push(Item {
            owner,
            mark,
            window,
        });
    }

    fn heading(&mut self, text: &str, style: PrintText) {
        let below = LINES_BELOW_HEADING * font::line_height(PrintText::Body);
        self.make_room(font::line_height(style) + below);
        let heading = self.element(Role::Heading(self.level));
        self.lines(text, style, heading, 0.0);
        self.end_block();
    }

    /// Writes `text` over as many lines as it needs, `x` millimetres from the margin.
    pub(crate) fn lines(&mut self, text: &str, style: PrintText, element: ElementId, x: f64) {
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

    /// Rows of samples, each with its meaning beside it.
    fn legend(&mut self, entries: &[LegendEntry]) {
        const STYLE: PrintText = PrintText::Label;
        let row_height = LEGEND_ROW.millimetres();
        self.within(Role::List(ListKind::Marked), |flow, _| {
            for row in flow.format.legend_rows(entries) {
                flow.make_room(row_height);
                let mut x = 0.0;
                for entry in row {
                    let width = match entry.width {
                        LegendWidth::Column => LEGEND_COLUMN.millimetres(),
                        LegendWidth::Row => flow.width(),
                    };
                    let width = width - LEGEND_SAMPLE.x - 2.0 * LEGEND_GAP;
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
}

/// Whether what follows stands on a new page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Room {
    /// The page had room.
    SamePage,
    /// A new page begins.
    NewPage,
}
