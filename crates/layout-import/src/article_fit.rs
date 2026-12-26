// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whether an article has the shape of an imported piece, and how it lies then.

use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Route;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedShape;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

/// How far the ends and the lengths of the ways may differ, in millimetres.
const DISTANCE: f64 = 0.5;
/// How far the directions of the ends may differ.
const KINK: Angle = Angle::from_degrees(1.0);
/// By how much another way to lay the article has to be better, in millimetres.
const BETTER: f64 = 0.01;

/// An article in the place of an imported piece.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArticleFit {
    pub(crate) placement: Placement,
    /// For each end of the piece the endpoint of the article.
    pub(crate) ends: Vec<EndpointIndex>,
    /// The sum of the distances between the ends, in millimetres.
    error: f64,
}

/// Whether `article` has the shape of `piece`, wherever they lie and in whatever order their ends
/// come.
#[must_use]
pub fn is_shape_of(piece: &ImportedShape, article: &TrackGeometry) -> bool {
    fit(piece, article).is_some()
}

/// Lays `article` where `piece` lies; `None` if it has another shape, or if ends of the piece are
/// missing and the others allow more than one place for the article.
pub(crate) fn fit(piece: &ImportedShape, article: &TrackGeometry) -> Option<ArticleFit> {
    let first = piece.ends().first()?;
    let missing = match piece {
        ImportedShape::Ways(_) | ImportedShape::Ends(_) => 0,
        ImportedShape::SomeEnds { missing, .. } => *missing,
    };
    if piece.ends().len() + missing != article.endpoints().len() {
        return None;
    }
    let fits = article.endpoints().iter().filter_map(|endpoint| {
        let placement = Placement::aligning(*endpoint, *first);
        let fit = laid(piece.ends(), article, placement)?;
        has_same_ways(piece, article, &fit.ends).then_some(fit)
    });
    let fits: Vec<_> = fits.collect();
    let is_certain = |best: &ArticleFit| {
        let mut places = fits.iter().map(|fit| fit.placement);
        missing == 0 || places.all(|place| is_same_place(article, best.placement, place))
    };
    let best = fits.iter().reduce(|best, fit| {
        if fit.error + BETTER < best.error {
            fit
        } else {
            best
        }
    });
    best.filter(|best| is_certain(best)).cloned()
}

/// Whether the article has its endpoints at the same points in both placements.
fn is_same_place(article: &TrackGeometry, one: Placement, other: Placement) -> bool {
    let ends = article.endpoints();
    let one: Vec<_> = ends.iter().map(|end| one.pose(*end)).collect();
    laid(&one, article, other).is_some()
}

/// The article in this place, if each of its endpoints is at an end of the piece.
fn laid(ends: &[Pose], article: &TrackGeometry, placement: Placement) -> Option<ArticleFit> {
    let mut endpoints: Vec<_> = article
        .endpoints()
        .iter()
        .enumerate()
        .map(|(index, endpoint)| (EndpointIndex(index), placement.pose(*endpoint)))
        .collect();
    let mut fit = ArticleFit {
        placement,
        ends: Vec::with_capacity(ends.len()),
        error: 0.0,
    };
    for end in ends {
        let gap = |endpoint: &Pose| endpoint.position.distance(end.position);
        let near = endpoints.iter().enumerate().filter(|(_, (_, endpoint))| {
            let kink = (endpoint.direction - end.direction).normalised();
            gap(endpoint) <= DISTANCE && kink.abs() <= KINK
        });
        let (place, _) =
            near.min_by(|(_, (_, one)), (_, (_, other))| gap(one).total_cmp(&gap(other)))?;
        let (index, endpoint) = endpoints.swap_remove(place);
        fit.ends.push(index);
        fit.error += gap(&endpoint);
    }
    Some(fit)
}

/// Whether the article has every way of the piece; a piece whose ways are not known agrees.
fn has_same_ways(piece: &ImportedShape, article: &TrackGeometry, ends: &[EndpointIndex]) -> bool {
    let ImportedShape::Ways(geometry) = piece else {
        return true;
    };
    let on_article =
        |end: Option<EndpointIndex>| end.and_then(|EndpointIndex(end)| ends.get(end).copied());
    geometry.routes().all(|way| {
        let joined = sorted([on_article(way.from()), on_article(way.to())]);
        article
            .routes()
            .any(|known| joined == sorted([known.from(), known.to()]) && is_as_long(way, known))
    })
}

fn sorted(mut ends: [Option<EndpointIndex>; 2]) -> [Option<EndpointIndex>; 2] {
    ends.sort_unstable();
    ends
}

fn is_as_long(one: &Route, other: &Route) -> bool {
    (one.length() - other.length()).abs() <= Length::from_millimetres(DISTANCE)
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_testkit::api::sample_track_articles;

    use super::*;

    fn shape(number: &str) -> TrackGeometry {
        let articles = sample_track_articles();
        let mut articles = articles.into_iter();
        let article = articles.find(|article| article.number().unwrap().number == number);
        article.unwrap().track.geometry
    }

    fn there() -> Placement {
        Placement::new(DVec2::new(500.0, -200.0), Angle::from_degrees(130.0))
    }

    #[test]
    fn an_article_is_laid_where_the_piece_lies() {
        for number in ["G230", "R360", "WL", "BWL", "K15", "DKW", "DS", "W3"] {
            let article = shape(number);
            let piece = ImportedShape::Ways(article.placed(there()));
            let fit = fit(&piece, &article).unwrap();
            assert!(fit.error < 1e-6, "{number}: {fit:?}");
            let gap = fit.placement.offset().distance(there().offset());
            assert!(gap < 1e-6, "{number}: {fit:?}");
        }
    }

    #[test]
    fn ends_may_come_in_another_order() {
        let article = shape("WL");
        let mut ends = article.placed(there()).endpoints().to_vec();
        ends.rotate_left(1);
        let fit = fit(&ImportedShape::Ends(ends), &article).unwrap();
        assert_eq!(fit.ends, [1, 2, 0].map(EndpointIndex));
    }

    #[test]
    fn missing_ends_come_from_an_article_that_fits_in_one_way_only() {
        let some = |number: &str, known: &[usize]| {
            let ends = shape(number).placed(there()).endpoints().to_vec();
            ImportedShape::SomeEnds {
                missing: ends.len() - known.len(),
                known: known.iter().map(|end| ends[*end]).collect(),
            }
        };
        for (number, known, is_certain) in [
            ("G230", [0].as_slice(), true),
            ("WL", &[0, 2], true),
            // The turnout could also begin at the other end of its straight track.
            ("WL", &[0, 1], false),
            // The curve could turn to either side of the end that is known.
            ("R360", &[0], false),
        ] {
            let fit = fit(&some(number, known), &shape(number));
            assert_eq!(fit.is_some(), is_certain, "{number}: {fit:?}");
        }
        assert_eq!(fit(&some("WL", &[0, 2]), &shape("G230")), None);
    }

    #[test]
    fn another_shape_does_not_fit() {
        for (piece, article) in [
            ("WL", "WR"),
            ("WL", "G230"),
            ("K15", "EKW"),
            ("R360", "G230"),
        ] {
            let piece = ImportedShape::Ways(shape(piece));
            let (one, other) = (fit(&piece, &shape(article)), article);
            if article == "EKW" {
                // A slip has the ways of a crossing and more.
                assert!(one.is_some());
            } else {
                assert_eq!(one, None, "{other}");
            }
        }
    }

    #[test]
    fn a_way_of_another_length_does_not_fit() {
        let article = shape("R360");
        let detour = article.length() * 2.0;
        let ends = article.endpoints().to_vec();
        let handle = |end: &Pose| end.position + end.reversed().tangent() * detour.millimetres();
        let [first, second] = ends.as_slice() else {
            panic!("a curve has two ends")
        };
        let points = [
            first.position,
            handle(first),
            handle(second),
            second.position,
        ];
        let way = spwk_geometry::api::Curve::bezier(spwk_geometry::api::Bezier(points)).unwrap();
        let piece = TrackGeometry::new(ends, [(String::new(), vec![vec![way]])]).unwrap();
        assert_eq!(fit(&ImportedShape::Ways(piece), &article), None);
    }
}
