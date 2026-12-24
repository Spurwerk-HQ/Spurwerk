// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What track of the same system offers: straights for a line and the distances of tracks
//! (R-TRK-22).

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NominalSize;
use spwk_catalogue::api::TrackPlace;
use spwk_track::api::Stock;
use spwk_track::api::TrackDistances;

use crate::project::Project;

impl Project {
    /// The straights of `catalogue` that belong to the track systems of `articles`, each in the
    /// version that the Project uses. For articles without a system, as imports have them, the
    /// brand, the scale and the gauge stand for it.
    #[must_use]
    pub fn straights_like(&self, articles: &[Arc<Article>], catalogue: &Catalogue) -> Stock {
        let is_alike = |one: &Arc<Article>| articles.iter().any(|other| are_alike(one, other));
        let alike = catalogue.articles().filter(|article| is_alike(article));
        // The pieces in use stay available if the Catalogue lacks them.
        let known = alike.filter_map(|article| self.version_to_place(article, catalogue));
        Stock::new(known.chain(articles.iter().cloned()))
    }

    /// How far track of the system of `article` lies apart. Where no system tells it for straights,
    /// the standard for its scale does.
    #[must_use]
    pub fn distances_like(&self, article: &Article, catalogue: &Catalogue) -> TrackDistances {
        let systems = article.track.systems.iter();
        let mut systems = systems.filter_map(|system| catalogue.system(*system));
        let own = systems.find_map(|system| system.track_spacing.known().copied());
        let standard = || {
            let size = NominalSize::of(article.track.scale)?;
            size.track_distance(TrackPlace::OpenLine)
        };
        let alike = catalogue.articles().filter(|one| are_alike(one, article));
        let radii = alike.filter_map(|article| {
            let Measures::Curve { radius, .. } = &article.track.measures else {
                return None;
            };
            radius.known().copied()
        });
        TrackDistances::new(own.or_else(standard), radii)
    }
}

fn are_alike(one: &Article, other: &Article) -> bool {
    let brand = |article: &Article| article.number().map(|number| number.brand.clone());
    let (first, second) = (&one.track, &other.track);
    if first.systems.is_empty() || second.systems.is_empty() {
        return first.scale == second.scale
            && first.gauge == second.gauge
            && brand(one).is_some_and(|name| Some(name) == brand(other));
    }
    let mut systems = first.systems.iter();
    systems.any(|system| second.systems.contains(system))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use spwk_catalogue::api::ArticleId;
    use spwk_catalogue::api::ArticleNumber;
    use spwk_catalogue::api::ImportedSet;
    use spwk_catalogue::api::Measures;
    use spwk_catalogue::api::NumberStatus;
    use spwk_catalogue::api::Origin;
    use spwk_catalogue::api::ThirdPartySource;
    use spwk_catalogue::api::TrackArticle;
    use spwk_catalogue::api::TrackSystemId;
    use spwk_catalogue::api::Value;
    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::Length;
    use spwk_shared_kernel::api::Scale;

    use super::*;

    const SYSTEM: &str = "3f2b8c1e-5d4a-4b6c-8e7f-0a1b2c3d4e5f";
    const OTHER: &str = "4f2b8c1e-5d4a-4b6c-8e7f-0a1b2c3d4e5f";

    fn system(id: &str) -> TrackSystemId {
        id.parse().unwrap()
    }

    fn article(key: u8, measures: Measures) -> Article {
        let (scale, gauge) = (Scale::new(87.0).unwrap(), Length::from_millimetres(16.5));
        Article {
            id: ArticleId::from_random([key; 16]),
            numbers: vec![ArticleNumber {
                brand: "Example".to_owned(),
                number: format!("G{key}"),
                status: NumberStatus::Current,
            }],
            names: BTreeMap::new(),
            origin: Origin::Own,
            replaced_by: None,
            sources: Vec::new(),
            track: TrackArticle::derived(scale, gauge, measures).unwrap(),
        }
    }

    /// Whether a straight that `change` alters serves beside a curve of the system `beside`.
    fn serves(beside: Option<&str>, change: impl Fn(&mut Article)) -> bool {
        let mut curve = article(
            1,
            Measures::Curve {
                radius: Value::plain(Length::from_millimetres(360.0)),
                angle: Value::plain(Angle::from_degrees(30.0)),
            },
        );
        curve.track.systems.extend(beside.map(system));
        let length = Value::plain(Length::from_millimetres(230.0));
        let mut straight = article(2, Measures::Straight { length });
        change(&mut straight);
        let source = ThirdPartySource {
            tool: "XTrackCAD".to_owned(),
            collection: "Example H0".to_owned(),
            licence: None,
            version: "1".to_owned(),
        };
        let set = ImportedSet::new(source, [curve.clone(), straight]);
        let catalogue = Catalogue::of(vec![Arc::new(set)]);
        let stock = Project::default().straights_like(&[Arc::new(curve)], &catalogue);
        !stock.is_empty()
    }

    #[test]
    fn straights_of_the_same_system_serve() {
        let with = |id| move |article: &mut Article| article.track.systems.extend([system(id)]);
        assert!(serves(Some(SYSTEM), with(SYSTEM)));
        assert!(!serves(Some(SYSTEM), with(OTHER)));
    }

    #[test]
    fn brand_scale_and_gauge_stand_for_an_unknown_system() {
        assert!(serves(None, |_| {}));
        assert!(serves(Some(SYSTEM), |_| {}));
        assert!(!serves(None, |article| {
            article.track.gauge = Length::from_millimetres(9.0);
        }));
        assert!(!serves(None, |article| {
            article.track.scale = Scale::new(160.0).unwrap();
        }));
        assert!(!serves(None, |article| {
            "Another".clone_into(&mut article.numbers[0].brand);
        }));
    }
}
