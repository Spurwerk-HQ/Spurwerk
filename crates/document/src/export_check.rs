// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a document lacks before it is accessible (ADR-0013 rule 9).

use crate::document::Alternative;
use crate::document::Document;

/// Something that a document lacks. No PDF is written while one is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExportFinding {
    /// The document has no title.
    NoTitle,
    /// Nobody knows the language of the document.
    NoLanguage,
    /// Nobody has said what the figure with this place in the reading order shows.
    NoAlternative(usize),
}

impl Document {
    /// What the document lacks, in the order in which it is read.
    #[must_use]
    pub fn check(&self) -> Vec<ExportFinding> {
        let title = self.title.trim().is_empty();
        let title = title.then_some(ExportFinding::NoTitle);
        let language = self.language.as_ref();
        let language = language.is_none_or(|tag| tag.trim().is_empty());
        let language = language.then_some(ExportFinding::NoLanguage);
        let figures = self.figures().enumerate();
        let figures = figures.filter(|(_, figure)| match &figure.alternative {
            Alternative::Text(text) => text.is_blank(),
            Alternative::Decorative => false,
            Alternative::Missing => true,
        });
        let figures = figures.map(|(place, _)| ExportFinding::NoAlternative(place));
        title.into_iter().chain(language).chain(figures).collect()
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_shared_kernel::api::Length;
    use spwk_shared_kernel::api::LengthUnit;
    use spwk_shared_kernel::api::MessageId;
    use spwk_shared_kernel::api::Scale;

    use super::*;
    use crate::document::Block;
    use crate::document::Figure;
    use crate::document::FigureContent;
    use crate::document::Section;
    use crate::drawing::Drawing;
    use crate::page::Edition;
    use crate::page::PageFormat;
    use crate::pixel_density::PixelDensity;
    use crate::text::Text;

    fn figure(alternative: Alternative) -> Block {
        Block::Figure(Figure {
            content: FigureContent::Drawing(Drawing::new(DVec2::ONE)),
            caption: None,
            alternative,
        })
    }

    fn document(title: &str, language: Option<&str>, blocks: Vec<Block>) -> Document {
        Document {
            sheet_title: None,
            title: title.to_owned(),
            kind: Text::message(MessageId::new("dialog-close")),
            language: language.map(str::to_owned),
            date: None,
            scale: None,
            lengths: LengthUnit::Millimetres,
            page: PageFormat::default(),
            edition: Edition::default(),
            density: PixelDensity::default(),
            blocks,
            data: None,
        }
    }

    #[test]
    fn fixed_editions_keep_the_paper_and_technical_margins_distinct() {
        let mut sheet = document("Harbour", Some("en-GB"), Vec::new());
        assert_eq!(sheet.edition, Edition::Dark);
        assert_eq!(Edition::PAPER, Edition::Light);
        assert_eq!(sheet.margin(), Length::from_millimetres(20.0));
        let prose = sheet.content_size();
        sheet.scale = Some(Scale::FULL_SIZE);
        for edition in Edition::ALL {
            sheet.edition = edition;
            assert_eq!(sheet.margin(), Length::from_millimetres(15.0));
            assert_eq!(sheet.content_size(), sheet.page.content_size());
            assert_eq!(sheet.content_size() - prose, DVec2::splat(10.0));
        }
        sheet.scale = None;
        sheet.blocks.push(Block::Section(Section {
            heading: Text::Plain("Plan".to_owned()),
            blocks: vec![figure(Alternative::Decorative)],
        }));
        assert_eq!(sheet.margin(), sheet.page.margin());
    }

    #[test]
    fn a_complete_document_lacks_nothing() {
        let described = Alternative::Text(Text::Plain("A circle of track".to_owned()));
        let blocks = vec![figure(described), figure(Alternative::Decorative)];
        assert_eq!(document("Harbour", Some("en-GB"), blocks).check(), []);
    }

    #[test]
    fn title_language_and_alternatives_are_missed() {
        let nested = Block::Section(Section {
            heading: Text::Plain("Plan".to_owned()),
            blocks: vec![
                figure(Alternative::Decorative),
                figure(Alternative::Missing),
            ],
        });
        let blank = figure(Alternative::Text(Text::Plain(" ".to_owned())));
        let mut document = document(" ", None, vec![nested, blank]);
        let found = document.check();
        let expected = [
            ExportFinding::NoTitle,
            ExportFinding::NoLanguage,
            ExportFinding::NoAlternative(1),
            ExportFinding::NoAlternative(2),
        ];
        assert_eq!(found, expected);

        // Drawings do not count.
        let image = crate::picture::tests::picture();
        let picture = Block::Figure(Figure {
            content: FigureContent::Picture(image),
            caption: None,
            alternative: Alternative::Missing,
        });
        document.blocks.extend([picture.clone(), picture]);
        document.describe_picture(1, Alternative::Decorative);
        document.describe_picture(2, Alternative::Decorative);
        let mut expected = expected.to_vec();
        expected.push(ExportFinding::NoAlternative(3));
        assert_eq!(document.check(), expected);
    }
}
