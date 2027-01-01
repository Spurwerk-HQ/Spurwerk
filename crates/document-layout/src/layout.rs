// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Pages with what is drawn on them.

use glam::DVec2;
use spwk_document::api::Document;
use spwk_document::api::Edition;
use spwk_document::api::Ink;
use spwk_document::api::LineKind;
use spwk_document::api::LineWeight;
use spwk_document::api::Path;
use spwk_document::api::Picture;
use spwk_l10n::api::Languages;
use spwk_l10n::api::SOURCE_LANGUAGE;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::Colour;
use spwk_theme::api::LinePattern;
use spwk_theme::api::PrintColour;
use spwk_theme::api::PrintLine;
use spwk_theme::api::PrintMode;
use spwk_theme::api::PrintPalette;
use spwk_theme::api::PrintText;

use crate::element::Element;
use crate::element::ElementId;
use crate::flow::Flow;
use crate::font;
use crate::font::Fonts;
use crate::furniture;
use crate::wording::Wording;

/// A document on its pages. Every position is in millimetres from the top left corner of a page,
/// with y pointing down.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// What the document is called as a whole, such as "Harbour – Parts list".
    pub title: String,
    /// The width and height of every page.
    pub page_size: DVec2,
    /// The pages, at least one.
    pub pages: Vec<Page>,
    /// The structure, beginning with the document itself.
    pub elements: Vec<Element>,
}

impl Layout {
    /// The images on the pages, in reading order.
    pub fn pictures(&self) -> impl Iterator<Item = &PlacedPicture> {
        self.pages.iter().flat_map(Page::pictures)
    }

    /// Whether a mark ends at the edge of a window.
    #[must_use]
    pub fn has_windows(&self) -> bool {
        let mut items = self.pages.iter().flat_map(|page| &page.items);
        items.any(|item| item.window.is_some())
    }
}

/// A page with its marks, the lowest first and those of the structure in reading order.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// The fixed page background and text colours.
    pub palette: PrintPalette,
    /// The marks.
    pub items: Vec<Item>,
}

impl Page {
    pub(crate) const fn new(palette: PrintPalette) -> Self {
        Self {
            palette,
            items: Vec::new(),
        }
    }

    /// The images on the page, in reading order.
    pub fn pictures(&self) -> impl Iterator<Item = &PlacedPicture> {
        self.items.iter().filter_map(|item| match &item.mark {
            Mark::Picture(picture) => Some(picture),
            Mark::Text(_) | Mark::Line(_) | Mark::Area(_) => None,
        })
    }
}

/// A mark with what it belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// What it belongs to.
    pub owner: Owner,
    /// What is drawn.
    pub mark: Mark,
    /// The area outside which it is not seen, if there is one.
    pub window: Option<Window>,
}

/// An upright area of a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    /// Its top left corner.
    pub at: DVec2,
    /// Its width and height.
    pub size: DVec2,
}

/// What a mark belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// An element of the structure.
    Element(ElementId),
    /// Nothing that a screen reader reads.
    Artifact(Artifact),
}

/// Why a mark is not part of the content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Artifact {
    /// It repeats on pages, such as the title block.
    Pagination,
    /// It only guides the eye, such as a line below a header row.
    Layout,
}

/// Something drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// Words on one line.
    Text(TextRun),
    /// A line.
    Line(Line),
    /// A filled area.
    Area(FilledArea),
    /// An image of the user's.
    Picture(PlacedPicture),
}

/// An image, upright on the page.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedPicture {
    /// Its top left corner.
    pub at: DVec2,
    /// The image and its size.
    pub picture: Picture,
}

/// Words on one line in one font, which has a glyph for each character.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    /// The left end of the baseline.
    pub at: DVec2,
    /// The words.
    pub text: String,
    /// Its role, which gives the font.
    pub style: PrintText,
    /// The size of the font in millimetres.
    pub size: f64,
    /// How far the baseline is turned to the left from running to the right.
    pub turn: Angle,
    /// The colour.
    pub colour: Colour,
}

impl TextRun {
    /// Level words in the size of their role.
    pub(crate) const fn new(at: DVec2, text: String, style: PrintText, colour: Colour) -> Self {
        Self {
            at,
            text,
            style,
            size: font::size(style),
            turn: Angle::ZERO,
            colour,
        }
    }
}

/// A line along a path.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Its course on the page.
    pub path: Path,
    /// Its width in millimetres.
    pub width: f64,
    /// Its colour.
    pub colour: Colour,
    /// Its pattern.
    pub pattern: LinePattern,
}

/// The area within a path. Where the path crosses itself, everything within is filled.
#[derive(Clone, Debug, PartialEq)]
pub struct FilledArea {
    /// Its edge on the page; a line from its end closes it.
    pub edge: Path,
    /// The colour that it is filled with.
    pub colour: Colour,
}

/// Why a document is not set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum LayoutError {
    /// A figure is larger than the area between the margins of its page.
    #[error("a figure is larger than its page")]
    FigureTooLarge,
    /// The drawing needs a shorter one-line title.
    #[error("the drawing title does not fit on a single line")]
    SheetTitleRequired,
    /// Nobody installed the language of the document.
    #[error("the language of the document is not installed")]
    Language,
    /// A bundled font cannot be read.
    #[error("a bundled font cannot be read")]
    Font,
}

/// Sets `document` in the words of `translator`.
///
/// # Errors
///
/// Returns an error if a figure or its single-line sheet title does not fit, or a font cannot be read.
pub fn lay_out(document: &Document, translator: &Translator) -> Result<Layout, LayoutError> {
    let fonts = Fonts::bundled()?;
    let wording = Wording::new(translator, document.lengths);
    let kind = wording.words(&document.kind);
    let title = if document.title.trim().is_empty() {
        kind
    } else {
        wording.pair(MessageId::new("print-title"), &document.title, &kind)
    };
    let mode = match document.edition {
        Edition::Dark => PrintMode::Dark,
        Edition::Light => PrintMode::Light,
        Edition::DarkContrast => PrintMode::DarkContrast,
        Edition::LightContrast => PrintMode::LightContrast,
    };
    let mut flow = Flow::new(document, PrintPalette::new(mode), &fonts, &wording);
    flow.title(&title, document)?;
    flow.blocks(&document.blocks)?;
    let (mut pages, elements) = flow.finish();
    furniture::add(&mut pages, document, &title, &fonts, &wording);
    Ok(Layout {
        title,
        page_size: document.page.size(),
        pages,
        elements,
    })
}

/// Sets `document` in the language that it names, or in the source language if it names none.
///
/// # Errors
///
/// Returns an error for a missing language or font, or if a figure or its sheet title does not fit.
pub fn lay_out_in_own_language(
    document: &Document,
    languages: &Languages,
) -> Result<Layout, LayoutError> {
    let language = document.language.as_deref();
    let translator = Translator::new(languages, language.unwrap_or(SOURCE_LANGUAGE))
        .map_err(|_unknown| LayoutError::Language)?;
    lay_out(document, &translator)
}

/// The colour of `ink` on paper.
pub(crate) fn colour(ink: Ink) -> Colour {
    match ink {
        Ink::Primary => PrintColour::Ink.colour(),
        Ink::Secondary => PrintColour::InkSecondary.colour(),
        Ink::Grid => PrintColour::Grid.colour(),
        Ink::Layer([red, green, blue]) => Colour::opaque(red, green, blue),
        Ink::Own([red, green, blue]) => Colour::opaque(red, green, blue)
            .legible_on(PrintColour::Paper.colour(), PrintColour::Ink.colour()),
    }
}

/// The colour of an area that is filled with `ink`.
pub(crate) fn tint(ink: Ink) -> Colour {
    let full = match ink {
        Ink::Own([red, green, blue]) => Colour::opaque(red, green, blue),
        Ink::Primary | Ink::Secondary | Ink::Grid | Ink::Layer(_) => colour(ink),
    };
    full.tint_on(PrintColour::Paper.colour())
}

/// The width of a line on paper in millimetres.
pub(crate) fn width(weight: LineWeight) -> f64 {
    let least = PrintLine::Fine.millimetres();
    match weight {
        LineWeight::Track => PrintLine::Track.millimetres(),
        LineWeight::Fine => least,
        LineWeight::Width(width) => width.millimetres().max(least),
    }
}

/// The pattern of a line on paper.
pub(crate) const fn pattern(kind: LineKind) -> LinePattern {
    match kind {
        LineKind::Solid => LinePattern::Solid,
        LineKind::Dashed => LinePattern::Dashed,
        LineKind::Dotted => LinePattern::Dotted,
        LineKind::DashDot => LinePattern::DashDot,
        LineKind::DashDotDot => LinePattern::DashDotDot,
        LineKind::Centre => LinePattern::Centre,
        LineKind::Phantom => LinePattern::Phantom,
    }
}
