// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What parts are called.

use spwk_document::api::Argument;
use spwk_document::api::Text;
use spwk_project::api::ArticleUse;
use spwk_project::api::Part;
use spwk_project::api::PartKind;
use spwk_shared_kernel::api::MessageId;

/// What the user calls a part, with articles named in `language` where they can be.
#[must_use]
pub fn part_name(kind: &PartKind, language: &str) -> Text {
    match kind {
        PartKind::Article(article) => {
            article_name(article, MessageId::new("part-article"), language)
        }
        PartKind::Flex(article) => article_name(article, MessageId::new("part-flex"), language),
        PartKind::FreeTrack => MessageId::new("part-free-track").into(),
        PartKind::RailJoiner => MessageId::new("part-rail-joiner").into(),
        PartKind::InsulatedRailJoiner => MessageId::new("part-insulated-rail-joiner").into(),
    }
}

/// How many are needed, in words where that cannot be told; track without an article has no number.
#[must_use]
pub fn part_quantity(part: &Part) -> Text {
    match part.quantity {
        Some(quantity) => {
            let count = vec![("count", Argument::Count(quantity))];
            Text::Message(MessageId::new("part-quantity"), count)
        }
        None if part.kind == PartKind::FreeTrack => Text::EMPTY,
        None => MessageId::new("part-quantity-unknown").into(),
    }
}

/// The name of `article`, where its data comes from, or else what `kind` says.
fn article_name(article: &ArticleUse, kind: MessageId, language: &str) -> Text {
    match article {
        ArticleUse::Embedded(article) => article
            .name(language)
            .map_or_else(|| kind.into(), |name| Text::Plain(name.to_owned())),
        ArticleUse::Referenced(reference) => {
            let source = &reference.source;
            let arguments = vec![
                ("tool", Argument::Text(source.tool.clone())),
                ("collection", Argument::Text(source.collection.clone())),
            ];
            Text::Message(MessageId::new("part-of-third-party"), arguments)
        }
        ArticleUse::Lost(_) => MessageId::new("part-lost").into(),
    }
}
