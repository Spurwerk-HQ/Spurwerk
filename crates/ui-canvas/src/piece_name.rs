// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user calls a piece of track.

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Measures;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Shape;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Piece;
use spwk_track::api::Source;

/// The name of `piece`, such as "Turnout 12, 24611".
#[must_use]
pub fn piece_name(project: &Project, piece: &Piece, translator: &Translator) -> String {
    let article = piece.source.article().and_then(|id| project.article(id));
    let number = piece.id.number().to_string();
    let names = Arguments::new()
        .text("kind", kind(piece, article))
        .text("number", &number);
    match article.and_then(article_number) {
        Some(article) => {
            let names = names.text("article", article);
            translator.text_with(MessageId::new("piece-name-with-article"), &names)
        }
        None => translator.text_with(MessageId::new("piece-name"), &names),
    }
}

/// What is special about `piece`, or `None` if nothing is.
#[must_use]
pub fn piece_state(piece: &Piece, is_selected: bool, translator: &Translator) -> Option<String> {
    let state = match (is_selected, piece.is_locked) {
        (true, true) => MessageId::new("piece-selected-and-locked"),
        (true, false) => MessageId::new("piece-selected"),
        (false, true) => MessageId::new("piece-locked"),
        (false, false) => return None,
    };
    Some(translator.text(state).into_owned())
}

fn article_number(article: &ArticleUse) -> Option<&str> {
    let number = match article {
        ArticleUse::Embedded(article) => article.number(),
        ArticleUse::Referenced(reference) => reference.number.as_ref(),
        ArticleUse::Lost(_) => None,
    };
    number.map(|number| number.number.as_str())
}

/// The kind as the messages select by it.
fn kind(piece: &Piece, article: Option<&ArticleUse>) -> &'static str {
    match piece.source {
        Source::Flex(_) => "flex",
        Source::Free => {
            let geometry = piece.geometry.as_deref();
            match geometry.and_then(|geometry| geometry.curves().first().map(Curve::shape)) {
                Some(Shape::Straight) => "straight",
                Some(Shape::Arc { .. }) => "curve",
                Some(Shape::Clothoid { .. }) => "easement",
                Some(Shape::Bezier(_)) => "bent",
                None => "other",
            }
        }
        Source::Article(_) => match article {
            Some(ArticleUse::Embedded(article)) => kind_of_article(article),
            Some(ArticleUse::Referenced(_) | ArticleUse::Lost(_)) | None => "other",
        },
    }
}

fn kind_of_article(article: &Article) -> &'static str {
    match article.track.measures {
        Measures::Straight { .. } => "straight",
        Measures::Curve { .. } => "curve",
        Measures::Turnout { .. } => "turnout",
        Measures::Flex { .. } => "flex",
        Measures::Other | _ => "other",
    }
}
