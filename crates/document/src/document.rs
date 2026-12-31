// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The structure of a document.

use glam::DVec2;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;

use crate::drawing::Drawing;
use crate::legend::LegendEntry;
use crate::page::Edition;
use crate::page::PROSE_MARGIN;
use crate::page::PageFormat;
use crate::picture::Picture;
use crate::pixel_density::PixelDensity;
use crate::table::Table;
use crate::text::Date;
use crate::text::Text;

/// Something to print or to export.
#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    /// The name of what it is about, such as the name of the Project; empty if there is none.
    pub title: String,
    /// Optional single line above a calibrated drawing, independent of the metadata title.
    pub sheet_title: Option<String>,
    /// What it is, such as "Parts list".
    pub kind: Text,
    /// The BCP 47 tag of its language.
    pub language: Option<String>,
    /// The day that it names.
    pub date: Option<Date>,
    /// The scale of its plans.
    pub scale: Option<Scale>,
    /// The unit in which it names lengths.
    pub lengths: LengthUnit,
    /// The paper.
    pub page: PageFormat,
    /// The fixed palette shared by preview and export.
    pub edition: Edition,
    /// How sharp it is in a format of pixels.
    pub density: PixelDensity,
    /// Its content in reading order.
    pub blocks: Vec<Block>,
    /// What the document says, as a file for programs that goes with it (ADR-0013 rule 3).
    pub data: Option<DataFile>,
}

/// A file inside another one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataFile {
    /// Its name with the extension, in ASCII.
    pub name: String,
    /// Its media type, such as `text/csv`.
    pub media_type: &'static str,
    /// What it is, for people.
    pub description: MessageId,
    /// What it holds.
    pub content: Vec<u8>,
}

/// A part of the content.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// A part with a heading of its own.
    Section(Section),
    /// Running text.
    Paragraph(Text),
    /// Items below one another.
    List(List),
    /// Rows and columns.
    Table(Table),
    /// A drawing or an image.
    Figure(Figure),
    /// What the lines of a drawing mean.
    Legend(Vec<LegendEntry>),
}

/// A part of a document with a heading, whose level follows from its place.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// The heading.
    pub heading: Text,
    /// The content below it.
    pub blocks: Vec<Block>,
}

/// Items below one another.
#[derive(Clone, Debug, PartialEq)]
pub struct List {
    /// Whether the order matters.
    pub kind: ListKind,
    /// The items.
    pub items: Vec<Text>,
}

/// Whether the order of a list matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKind {
    /// Each item has its number.
    Numbered,
    /// Each item has the same mark.
    Marked,
}

/// Something to look at in the text.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    /// What is seen.
    pub content: FigureContent,
    /// The words above it.
    pub caption: Option<Text>,
    /// What someone hears who does not see it.
    pub alternative: Alternative,
}

/// What a figure shows.
#[derive(Clone, Debug, PartialEq)]
pub enum FigureContent {
    /// Lines and words to scale.
    Drawing(Drawing),
    /// An image of the user's.
    Picture(Picture),
}

impl FigureContent {
    /// The width and height in millimetres.
    #[must_use]
    pub const fn size(&self) -> DVec2 {
        match self {
            Self::Drawing(drawing) => drawing.size,
            Self::Picture(picture) => picture.size,
        }
    }
}

/// What stands for a figure for someone who does not see it.
#[derive(Clone, Debug, PartialEq)]
pub enum Alternative {
    /// These words.
    Text(Text),
    /// Nothing, because the figure only decorates.
    Decorative,
    /// Nobody has said it yet.
    Missing,
}

impl Block {
    fn needs_technical_width(&self) -> bool {
        match self {
            Self::Section(section) => section.blocks.iter().any(Self::needs_technical_width),
            Self::Figure(figure) => matches!(figure.content, FigureContent::Drawing(_)),
            Self::Legend(_) => true,
            Self::Paragraph(_) | Self::List(_) | Self::Table(_) => false,
        }
    }
}

impl Document {
    /// Whether the first block requires a single title above a fixed drawing field.
    #[must_use]
    pub fn has_drawing_title(&self) -> bool {
        matches!(
            self.blocks.first(),
            Some(Block::Figure(f)) if matches!(f.content, FigureContent::Drawing(_))
        )
    }

    /// Whether this sheet reserves space for a scale drawing or its legend.
    #[must_use]
    pub fn is_technical_sheet(&self) -> bool {
        self.scale.is_some() || self.blocks.iter().any(Block::needs_technical_width)
    }

    /// The free edge, preserving the scale and legend columns of technical sheets.
    #[must_use]
    pub fn margin(&self) -> Length {
        if self.is_technical_sheet() {
            self.page.margin()
        } else {
            PROSE_MARGIN
        }
    }

    /// The available space between the margins and above the title block in millimetres.
    #[must_use]
    pub fn content_size(&self) -> DVec2 {
        self.page.within(self.margin())
    }

    /// The figures in reading order.
    pub fn figures(&self) -> impl Iterator<Item = &Figure> {
        let mut figures = Vec::new();
        collect_figures(&self.blocks, &mut figures);
        figures.into_iter()
    }

    /// Says what stands for the image with this place among the images in the reading order.
    pub fn describe_picture(&mut self, place: usize, alternative: Alternative) {
        let mut left = place;
        if let Some(figure) = picture_mut(&mut self.blocks, &mut left) {
            figure.alternative = alternative;
        }
    }
}

fn collect_figures<'a>(blocks: &'a [Block], figures: &mut Vec<&'a Figure>) {
    for block in blocks {
        match block {
            Block::Section(section) => collect_figures(&section.blocks, figures),
            Block::Figure(figure) => figures.push(figure),
            Block::Paragraph(_) | Block::List(_) | Block::Table(_) | Block::Legend(_) => {}
        }
    }
}

/// The image that follows `left` others, which counts those before it down.
fn picture_mut<'a>(blocks: &'a mut [Block], left: &mut usize) -> Option<&'a mut Figure> {
    blocks.iter_mut().find_map(|block| match block {
        Block::Section(section) => picture_mut(&mut section.blocks, left),
        Block::Figure(figure) => {
            let FigureContent::Picture(_) = figure.content else {
                return None;
            };
            if *left == 0 {
                return Some(figure);
            }
            *left -= 1;
            None
        }
        Block::Paragraph(_) | Block::List(_) | Block::Table(_) | Block::Legend(_) => None,
    })
}
