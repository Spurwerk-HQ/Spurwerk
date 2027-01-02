// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What parts are called.

use spwk_catalogue::api::ThirdPartySource;
use spwk_document::api::Argument;
use spwk_document::api::Text;
use spwk_project::api::ArticleUse;
use spwk_project::api::Balance;
use spwk_project::api::ComparedPart;
use spwk_project::api::ListedPart;
use spwk_project::api::Part;
use spwk_project::api::PartKind;
use spwk_shared_kernel::api::MessageId;

/// What the user calls a part, with articles named in `language` where they can be.
#[must_use]
pub fn part_name(kind: &PartKind, language: &str) -> Text {
    let system = kind.system().and_then(|system| system.name(language));
    match kind {
        PartKind::Article(article) => {
            article_name(article, MessageId::new("part-article"), language)
        }
        PartKind::Flex(article) => article_name(article, MessageId::new("part-flex"), language),
        PartKind::FreeTrack => MessageId::new("part-free-track").into(),
        PartKind::RailJoiner(_) => match system {
            Some(system) => joiner(MessageId::new("part-rail-joiner-of"), system),
            None => MessageId::new("part-rail-joiner-any").into(),
        },
        PartKind::InsulatedRailJoiner(_) => match system {
            Some(system) => joiner(MessageId::new("part-insulated-rail-joiner-of"), system),
            None => MessageId::new("part-insulated-rail-joiner-any").into(),
        },
    }
}

/// The number under which the part is sold, in words where a joiner has one that is not known.
#[must_use]
pub fn part_number(kind: &PartKind) -> Text {
    match (kind.number(), kind) {
        (Some(number), _) => Text::Plain(number.to_owned()),
        (None, PartKind::RailJoiner(_) | PartKind::InsulatedRailJoiner(_)) => {
            MessageId::new("part-number-unknown").into()
        }
        (None, PartKind::Article(_) | PartKind::Flex(_) | PartKind::FreeTrack) => Text::EMPTY,
    }
}

fn joiner(kind: MessageId, system: &str) -> Text {
    Text::Message(kind, vec![("system", Argument::Text(system.to_owned()))])
}

/// How many are needed, in words where that cannot be told; track without an article has no number.
#[must_use]
pub fn part_quantity(part: &Part) -> Text {
    if part.quantity.is_none() && part.kind == PartKind::FreeTrack {
        return Text::EMPTY;
    }
    quantity_text(part.quantity)
}

/// How many there are, in words where nobody knows.
#[must_use]
pub fn quantity_text(quantity: Option<usize>) -> Text {
    match quantity {
        Some(quantity) => counted(MessageId::new("part-quantity"), quantity),
        None => MessageId::new("part-quantity-unknown").into(),
    }
}

/// What the plan or else the file with the list calls a part, with articles named in `language`
/// where they can be.
#[must_use]
pub fn compared_name(part: &ComparedPart, language: &str) -> Text {
    let needed = part.kind.as_ref().map(|kind| part_name(kind, language));
    needed
        .or_else(|| Some(listed_name(part.listed.as_ref()?, language)))
        .unwrap_or(Text::EMPTY)
}

/// What a file calls a part, or else what its article is called; empty where nobody knows.
#[must_use]
pub fn listed_name(part: &ListedPart, language: &str) -> Text {
    let name = part.name_in(language);
    Text::Plain(name.unwrap_or_default().to_owned())
}

/// How what a file holds differs from what the plan needs.
#[must_use]
pub fn balance_text(balance: Balance) -> Text {
    match balance {
        Balance::Missing(count) => counted(MessageId::new("balance-missing"), count),
        Balance::Exact => MessageId::new("balance-exact").into(),
        Balance::Spare(count) => counted(MessageId::new("balance-spare"), count),
        Balance::Unknown => MessageId::new("part-quantity-unknown").into(),
    }
}

fn counted(id: MessageId, count: usize) -> Text {
    Text::Message(id, vec![("count", Argument::Count(count))])
}

/// The name of `article`, where its data comes from, or else what `kind` says.
fn article_name(article: &ArticleUse, kind: MessageId, language: &str) -> Text {
    match article {
        ArticleUse::Embedded(article) => article
            .name(language)
            .map_or_else(|| kind.into(), |name| Text::Plain(name.to_owned())),
        ArticleUse::Referenced(reference) => third_party(&reference.source),
        ArticleUse::Lost(_) => MessageId::new("part-lost").into(),
    }
}

/// Where an article of `source` comes from.
pub(crate) fn third_party(source: &ThirdPartySource) -> Text {
    let arguments = vec![
        ("tool", Argument::Text(source.tool.clone())),
        ("collection", Argument::Text(source.collection.clone())),
    ];
    Text::Message(MessageId::new("part-of-third-party"), arguments)
}
