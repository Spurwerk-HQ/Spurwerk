// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A line of the parts list as both formats write it.

use serde::Serialize;
use spwk_ports_interchange::api::ExportSource;
use spwk_prices::api::Price;
use spwk_project::api::ArticleUse;
use spwk_project::api::Part;
use spwk_project::api::PartKind;

/// Lengths are written to a thousandth of a millimetre.
const STEPS_PER_MILLIMETRE: f64 = 1000.0;

/// What a part is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub(crate) enum RowKind {
    /// Track that is laid as it is sold.
    Track,
    /// Track that is bent and cut on the layout.
    FlexTrack,
    /// Track that no article is chosen for.
    TrackWithoutArticle,
    /// A joiner that connects two rails.
    RailJoiner,
    /// A joiner that keeps two rails apart electrically.
    InsulatedRailJoiner,
}

impl RowKind {
    /// The name in the files.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Track => "track",
            Self::FlexTrack => "flex-track",
            Self::TrackWithoutArticle => "track-without-article",
            Self::RailJoiner => "rail-joiner",
            Self::InsulatedRailJoiner => "insulated-rail-joiner",
        }
    }
}

/// A part that the layout needs. A member that is not known is left out.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) struct Row {
    /// What the part is.
    pub(crate) kind: RowKind,
    /// How many are needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) quantity: Option<usize>,
    /// The brand of the article.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) brand: Option<String>,
    /// The number of the article as the brand writes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) number: Option<String>,
    /// The name of the article in the language of the file, or in another where that is missing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    /// The track system that a joiner belongs to, named like an article.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) track_system: Option<String>,
    /// How much track is laid, in millimetres, for track that is cut to length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) track_laid_mm: Option<f64>,
    /// Where the data of the article comes from, if it belongs to another program.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) source: Option<RowSource>,
    /// What the part costs, if the user has a price for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) price: Option<RowPrice>,
}

/// The data of another program that an article comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub(crate) struct RowSource {
    /// The program.
    pub(crate) tool: String,
    /// What the data is called there.
    pub(crate) collection: String,
}

/// What a part costs. Amounts are decimal numbers as text, so that no reader rounds them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub(crate) struct RowPrice {
    /// The price of one.
    pub(crate) unit: String,
    /// The price of as many as are needed, if that is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) total: Option<String>,
    /// The three-letter code of the currency.
    pub(crate) currency: String,
}

impl RowPrice {
    fn new(price: Price, quantity: Option<usize>) -> Self {
        let total = quantity.map(|quantity| price.times(quantity).amount.to_string());
        Self {
            unit: price.amount.to_string(),
            total,
            currency: price.currency.to_string(),
        }
    }
}

/// The parts that the Project of `source` needs.
pub(crate) fn rows(source: ExportSource<'_>) -> Vec<Row> {
    let parts = source.project.parts(source.catalogue, |_| true).into_iter();
    let row = |part: Part| {
        let price = source.prices.price_of(part.kind.names());
        let price = price.map(|price| RowPrice::new(price, part.quantity));
        row(&part, source.language, price)
    };
    parts.map(row).collect()
}

/// The line for `part`.
fn row(part: &Part, language: &str, price: Option<RowPrice>) -> Row {
    let kind = match part.kind {
        PartKind::Article(_) => RowKind::Track,
        PartKind::Flex(_) => RowKind::FlexTrack,
        PartKind::FreeTrack => RowKind::TrackWithoutArticle,
        PartKind::RailJoiner(_) => RowKind::RailJoiner,
        PartKind::InsulatedRailJoiner(_) => RowKind::InsulatedRailJoiner,
    };
    let article = part.kind.article();
    let (name, source) = match article {
        Some(ArticleUse::Embedded(article)) => (article.name(language), None),
        Some(ArticleUse::Referenced(reference)) => {
            let source = RowSource {
                tool: reference.source.tool.clone(),
                collection: reference.source.collection.clone(),
            };
            (None, Some(source))
        }
        Some(ArticleUse::Lost(_)) | None => (None, None),
    };
    let length = part.length.map(|length| {
        let steps = (length.millimetres() * STEPS_PER_MILLIMETRE).round();
        steps / STEPS_PER_MILLIMETRE
    });
    let system = part.kind.system().and_then(|system| system.name(language));
    Row {
        kind,
        quantity: part.quantity,
        brand: part.kind.brand().map(str::to_owned),
        number: part.kind.number().map(str::to_owned),
        name: name.map(str::to_owned),
        track_system: system.map(str::to_owned),
        track_laid_mm: length,
        source,
        price,
    }
}
