// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which article of a maker an object of a plan probably is (ADR-0060 rule 4).

use std::ops::RangeInclusive;
use std::sync::Arc;

use spwk_shared_kernel::api::plain_line;
use spwk_track::api::ImportedAs;

use crate::plan::ArticleNumber;
use crate::plan::OwnArticle;

/// The name of the program.
pub(crate) const TOOL: &str = "WinTrack";

/// The numbers of the library that follow the article numbers of one maker.
struct Series {
    brand: &'static str,
    library: RangeInclusive<u16>,
    /// What the article number has more than that of the library.
    more: u32,
}

/// Every series that the plans revealed.
const SERIES: [Series; 1] = [Series {
    brand: "Tillig",
    library: 5100..=5399,
    more: 80_000,
}];

/// What the file calls an object: the name and number of an own article, or the number in the
/// library, which is no article number.
pub(crate) fn label(article: ArticleNumber, own: Option<&OwnArticle>) -> Arc<ImportedAs> {
    let ArticleNumber(library) = article;
    let clean = |text: &str| plain_line(text).trim().to_owned();
    let (number, name) = own.map_or_else(
        || (String::new(), library.to_string()),
        |own| (clean(&own.number), clean(&own.name)),
    );
    Arc::new(ImportedAs {
        tool: TOOL.to_owned(),
        brand: String::new(),
        number,
        name,
    })
}

/// The article that the numbers point to.
pub(crate) fn suggestion(
    article: ArticleNumber,
    own: Option<&OwnArticle>,
) -> Option<Arc<ImportedAs>> {
    let ArticleNumber(library) = article;
    let found = SERIES.iter().find_map(|series| {
        let number = match own {
            None => Some(u32::from(library) + series.more),
            Some(own) => own.number.trim().parse().ok(),
        }?;
        let library = u16::try_from(number.checked_sub(series.more)?).ok()?;
        let is_member = series.library.contains(&library);
        is_member.then_some((series.brand, number))
    });
    let (brand, number) = found?;
    Some(Arc::new(ImportedAs {
        tool: TOOL.to_owned(),
        brand: brand.to_owned(),
        number: number.to_string(),
        name: String::new(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(number: &str) -> OwnArticle {
        OwnArticle {
            name: "Flex\n".to_owned(),
            number: number.to_owned(),
            drawing: String::new(),
        }
    }

    #[test]
    fn a_number_of_a_known_series_suggests_an_article() {
        let suggested = |library, own: Option<OwnArticle>| {
            let suggestion = suggestion(ArticleNumber(library), own.as_ref());
            suggestion.map(|article| (article.brand.clone(), article.number.clone()))
        };
        let tillig = |number: &str| Some(("Tillig".to_owned(), number.to_owned()));
        assert_eq!(suggested(5100, None), tillig("85100"));
        assert_eq!(suggested(5399, None), tillig("85399"));
        assert_eq!(suggested(5400, None), None);
        assert_eq!(suggested(55_001, Some(own("85125"))), tillig("85125"));
        assert_eq!(suggested(55_001, Some(own("6200"))), None);
        // An own article can have any number of the library.
        assert_eq!(suggested(5100, Some(own(""))), None);
    }

    #[test]
    fn a_label_says_only_what_the_file_says() {
        let library = label(ArticleNumber(5118), None);
        assert_eq!((&*library.number, &*library.name), ("", "5118"));
        let flex = label(ArticleNumber(55_001), Some(&own("85125")));
        assert_eq!((&*flex.number, &*flex.name), ("85125", "Flex"));
        assert_eq!(flex.brand, "");
    }
}
