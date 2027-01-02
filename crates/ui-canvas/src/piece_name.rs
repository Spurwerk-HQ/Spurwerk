// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user calls a piece of track.

use spwk_catalogue::api::Article;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackGeometry;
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
pub(crate) fn piece_name(project: &Project, piece: &Piece, translator: &Translator) -> String {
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

/// Every kind that a name tells apart.
pub(crate) const KINDS: [&str; 13] = [
    "straight",
    "curve",
    "turnout",
    "curved-turnout",
    "crossing",
    "slip",
    "turntable",
    "transfer-table",
    "flex",
    "easement",
    "bent",
    "placeholder",
    "other",
];

/// The kind of `piece` in `project` as the messages select by it.
pub(crate) fn kind_in(project: &Project, piece: &Piece) -> &'static str {
    let article = piece.source.article().and_then(|id| project.article(id));
    kind(piece, article)
}

fn article_number(article: &ArticleUse) -> Option<&str> {
    article.number().map(|number| number.number.as_str())
}

fn kind(piece: &Piece, article: Option<&ArticleUse>) -> &'static str {
    match piece.source {
        _ if piece.geometry.is_none() => "placeholder",
        Source::Flex(_) => "flex",
        Source::Free => piece
            .geometry
            .as_deref()
            .map_or("placeholder", kind_of_free),
        Source::Article(_) | Source::Cut(_) => match article {
            Some(ArticleUse::Embedded(article)) => kind_of_article(article),
            Some(ArticleUse::Referenced(_) | ArticleUse::Lost(_)) | None => "other",
        },
    }
}

/// The kind of free track with this shape.
fn kind_of_free(geometry: &TrackGeometry) -> &'static str {
    if geometry.routes().nth(1).is_some() {
        return kind_of_ways(geometry);
    }
    match geometry.curves().first().map(Curve::shape) {
        Some(Shape::Straight) => "straight",
        Some(Shape::Arc { .. }) => "curve",
        Some(Shape::Clothoid { .. }) => "easement",
        Some(Shape::Bezier(_)) => "bent",
        None => "other",
    }
}

/// The kind of track with several ways: a turnout has an end that every way in every position uses,
/// and a crossing has no moving parts.
fn kind_of_ways(geometry: &TrackGeometry) -> &'static str {
    let is_shared = |index| {
        let mut routes = geometry.routes();
        routes.all(|route| route.from() == Some(index) || route.to() == Some(index))
    };
    let mut ends = (0..geometry.endpoints().len()).map(EndpointIndex);
    match geometry.positions().len() {
        0 | 1 => "crossing",
        _ if ends.any(is_shared) => "turnout",
        _ => "other",
    }
}

fn kind_of_article(article: &Article) -> &'static str {
    match article.track.measures {
        Measures::Straight { .. } => "straight",
        Measures::Curve { .. } => "curve",
        Measures::Turnout { .. } => "turnout",
        Measures::CurvedTurnout { .. } => "curved-turnout",
        Measures::Crossing { .. } => "crossing",
        Measures::Slip { .. } => "slip",
        Measures::Turntable { .. } => "turntable",
        Measures::TransferTable { .. } => "transfer-table",
        Measures::Flex { .. } => "flex",
        Measures::Other | _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_geometry::api::Side;
    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::Length;

    use super::*;

    fn line(from: [f64; 2], to: [f64; 2]) -> Curve {
        Curve::between(DVec2::from(from), DVec2::from(to)).unwrap()
    }

    fn shape(positions: Vec<Vec<Curve>>) -> TrackGeometry {
        let curves = positions.iter().flatten();
        let ends = curves.flat_map(|curve| [curve.start().reversed(), curve.end()]);
        let mut different = Vec::new();
        for end in ends {
            if !different.contains(&end) {
                different.push(end);
            }
        }
        let positions = positions.into_iter().map(|ways| {
            let ways = ways.into_iter().map(|curve| vec![curve]).collect();
            (String::new(), ways)
        });
        TrackGeometry::new(different, positions).unwrap()
    }

    #[test]
    fn free_track_with_several_ways_is_named_by_how_they_meet() {
        let through = line([0.0, 0.0], [100.0, 0.0]);
        let branch = Curve::arc(
            through.start(),
            Length::from_millimetres(400.0),
            Side::Left,
            Angle::from_degrees(15.0),
        );
        let across = line([50.0, -50.0], [50.0, 50.0]);
        let turnout = shape(vec![vec![through], vec![branch.unwrap()]]);
        let crossing = shape(vec![vec![through, across]]);
        let bridge = shape(vec![vec![through], vec![across]]);
        let kinds = [&turnout, &crossing, &bridge].map(kind_of_free);
        assert_eq!(kinds, ["turnout", "crossing", "other"]);
        assert_eq!(kind_of_free(&TrackGeometry::of_curve(through)), "straight");
    }
}
