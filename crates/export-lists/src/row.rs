// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A line of the parts list as both formats write it.

use serde::Serialize;
use spwk_ports_interchange::api::ExportSource;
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
    /// How much track is laid, in millimetres, for track that is cut to length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) track_laid_mm: Option<f64>,
    /// Where the data of the article comes from, if it belongs to another program.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) source: Option<RowSource>,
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

/// The parts that the Project of `source` needs.
pub(crate) fn rows(source: ExportSource<'_>) -> Vec<Row> {
    let parts = source.project.parts().into_iter();
    parts
        .filter_map(|part| row(&part, source.language))
        .collect()
}

/// The line for `part`, or `None` for a kind that the formats do not know.
fn row(part: &Part, language: &str) -> Option<Row> {
    let kind = match part.kind {
        PartKind::Article(_) => RowKind::Track,
        PartKind::Flex(_) => RowKind::FlexTrack,
        PartKind::FreeTrack => RowKind::TrackWithoutArticle,
        PartKind::RailJoiner => RowKind::RailJoiner,
        PartKind::InsulatedRailJoiner => RowKind::InsulatedRailJoiner,
        _ => return None,
    };
    let article = part.kind.article();
    let number = article.and_then(ArticleUse::number);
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
    Some(Row {
        kind,
        quantity: part.quantity,
        brand: number.map(|number| number.brand.clone()),
        number: number.map(|number| number.number.clone()),
        name: name.map(str::to_owned),
        track_laid_mm: length,
        source,
    })
}
