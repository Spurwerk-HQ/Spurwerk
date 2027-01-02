// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What another version of an article changes, value by value.

use spwk_catalogue::api::Article;
use spwk_project::api::ArticleUpdate;
use spwk_shared_kernel::api::MessageId;

use crate::article_facts;
use crate::article_facts::Fact;
use crate::article_facts::FactContext;
use crate::measure_text::with_unit;

/// A property with its value in both versions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Difference {
    pub(crate) property: String,
    pub(crate) used: String,
    pub(crate) offered: String,
}

/// Everything that `update` changes. It is never empty.
pub(crate) fn of(update: &ArticleUpdate, context: FactContext<'_>) -> Vec<Difference> {
    let text = |id| context.translator.text(id).into_owned();
    let Some(used) = &update.used else {
        return vec![Difference {
            property: text(MessageId::new("update-version")),
            used: text(MessageId::new("update-not-here")),
            offered: text(MessageId::new("update-offered")),
        }];
    };
    let facts = [used, &update.offered].map(|article| article_facts::of(article, context));
    let mut differences = compared(facts);
    let shapes = [used, &update.offered].map(|article| &article.track.geometry);
    if shapes[0] != shapes[1] {
        differences.push(shape(used, &update.offered, context));
    }
    if differences.is_empty() {
        let same = text(MessageId::new("update-same-values"));
        differences.push(Difference {
            property: text(MessageId::new("update-evidence")),
            used: same.clone(),
            offered: same,
        });
    }
    differences
}

/// The properties whose value or status differs, in the order of the used version; those that only
/// the offered one has come last.
fn compared([used, offered]: [Vec<Fact>; 2]) -> Vec<Difference> {
    let mut offered: Vec<_> = offered.into_iter().map(Some).collect();
    let mut differences = Vec::new();
    for fact in used {
        let mut places = offered.iter_mut();
        let same = places.find(|one| {
            let one = one.as_ref();
            one.is_some_and(|one| one.property == fact.property)
        });
        let other = same.and_then(Option::take).unwrap_or_default();
        differences.extend(difference(fact, other));
    }
    for fact in offered.into_iter().flatten() {
        differences.extend(difference(Fact::default(), fact));
    }
    differences
}

fn difference(used: Fact, offered: Fact) -> Option<Difference> {
    let property = if used.property.is_empty() {
        offered.property
    } else {
        used.property
    };
    let (used, offered) = if used.value == offered.value {
        (used.certainty, offered.certainty)
    } else {
        (used.value, offered.value)
    };
    (used != offered).then_some(Difference {
        property,
        used,
        offered,
    })
}

/// Tells other shapes apart by the length of the track, as far as that differs.
fn shape(used: &Article, offered: &Article, context: FactContext<'_>) -> Difference {
    let [used, offered] = [used, offered].map(|article| {
        let length = article.track.geometry.length();
        with_unit(length, context.translator, context.unit)
    });
    let text = |id| context.translator.text(id).into_owned();
    if used == offered {
        Difference {
            property: text(MessageId::new("update-shape")),
            used: String::new(),
            offered: text(MessageId::new("update-other-shape")),
        }
    } else {
        Difference {
            property: text(MessageId::new("update-track-length")),
            used,
            offered,
        }
    }
}
