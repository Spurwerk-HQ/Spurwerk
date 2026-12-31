// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The title block that every page carries (design system 17 §5).

use glam::DVec2;
use spwk_document::api::Argument;
use spwk_document::api::Document;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document::api::Text;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::Colour;
use spwk_theme::api::LinePattern;
use spwk_theme::api::PrintLine;
use spwk_theme::api::PrintText;

use crate::font;
use crate::font::Fonts;
use crate::layout::Artifact;
use crate::layout::Item;
use crate::layout::Line;
use crate::layout::Mark;
use crate::layout::Owner;
use crate::layout::Page;
use crate::layout::TextRun;
use crate::wording::Wording;

const STYLE: PrintText = PrintText::Label;
/// The least space between the texts at both ends in millimetres.
const GAP: f64 = 5.0;
/// The space between the line and the texts below it in millimetres.
const RULE_GAP: f64 = 1.0;

/// Adds the title block to every page of `document`, which is called `title`.
pub(crate) fn add(
    pages: &mut [Page],
    document: &Document,
    title: &str,
    fonts: &Fonts,
    wording: &Wording<'_>,
) {
    let scale = document.scale.map_or_else(String::new, |scale| {
        let ratio = vec![("ratio", Argument::Scale(scale))];
        wording.words(&Text::Message(MessageId::new("print-scale"), ratio))
    });
    let paper = document.page.paper.name();
    let day = document.date.map(|date| wording.date(date));
    let day = day.map_or_else(
        || paper.to_owned(),
        |day| wording.pair(MessageId::new("print-date-and-paper"), &day, paper),
    );
    let margin = document.margin().millimetres();
    let count = pages.len();
    for (index, page) in pages.iter_mut().enumerate() {
        let block = TitleBlock {
            fonts,
            margin,
            page: document.page.size(),
            ink: page.palette.secondary,
        };
        let number = vec![
            ("page", Argument::Count(index + 1)),
            ("pages", Argument::Count(count)),
        ];
        let number = wording.words(&Text::Message(MessageId::new("print-page"), number));
        page.items.push(block.rule());
        page.items.extend(block.line(1, title, &number));
        page.items.extend(block.line(0, &scale, &day));
    }
}

struct TitleBlock<'a> {
    fonts: &'a Fonts,
    margin: f64,
    page: DVec2,
    ink: Colour,
}

impl TitleBlock<'_> {
    /// The line above the texts.
    fn rule(&self) -> Item {
        let y = self.page.y - self.margin - 2.0 * font::line_height(STYLE) - RULE_GAP;
        let path = Path {
            start: DVec2::new(self.margin, y),
            segments: vec![Segment::Line(DVec2::new(self.page.x - self.margin, y))],
        };
        artifact(Mark::Line(Line {
            path,
            width: PrintLine::Fine.millimetres(),
            colour: self.ink,
            pattern: LinePattern::Solid,
        }))
    }

    /// Texts at both ends of a line with `below` more lines below it; the left one gives way.
    fn line(&self, below: u8, left: &str, right: &str) -> impl Iterator<Item = Item> {
        let right = self.fonts.drawable(right, STYLE);
        let right_width = self.fonts.width(&right, STYLE);
        let room = self.page.x - 2.0 * self.margin - GAP - right_width;
        let left = self.fonts.cut(left, STYLE, room);
        let top = self.page.y - self.margin - f64::from(below + 1) * font::line_height(STYLE);
        let y = top + font::baseline(STYLE);
        let ends = [
            (left, self.margin),
            (right, self.page.x - self.margin - right_width),
        ];
        let ends = ends.into_iter().filter(|(text, _)| !text.is_empty());
        ends.map(move |(text, x)| {
            let colour = self.ink;
            let run = TextRun::new(DVec2::new(x, y), text, STYLE, colour);
            artifact(Mark::Text(run))
        })
    }
}

const fn artifact(mark: Mark) -> Item {
    Item {
        owner: Owner::Artifact(Artifact::Pagination),
        mark,
        window: None,
    }
}
