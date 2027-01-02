// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which articles of the Catalogue are shown (R-TRK-1).

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

/// How far scale and gauge of a Project may differ from those of articles that belong to it, as a
/// share. The standards and the manufacturers round differently, as 1:87 and 1:87.1.
const SIZE_TOLERANCE: f64 = 0.02;

/// The scale and the gauge that track has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TrackSize {
    pub(crate) scale: Scale,
    pub(crate) gauge: Length,
}

/// What articles have to match.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Filter {
    /// Words that all have to stand in a number, a name or a brand.
    pub(crate) text: String,
    /// `None` for every size.
    pub(crate) size: Option<TrackSize>,
    /// `None` for every brand.
    pub(crate) brand: Option<String>,
}

/// What the articles of a Catalogue can be filtered by.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct FilterChoices {
    /// The sizes, the largest models first.
    pub(crate) sizes: Vec<TrackSize>,
    /// The brands in the order of the alphabet.
    pub(crate) brands: Vec<String>,
}

impl TrackSize {
    fn of(article: &Article) -> Self {
        Self {
            scale: article.track.scale,
            gauge: article.track.gauge,
        }
    }

    /// The size that the Project is planned in, if both values are set.
    pub(crate) fn of_project(settings: &ProjectSettings) -> Option<Self> {
        let (scale, gauge) = settings.scale().zip(settings.gauge())?;
        Some(Self { scale, gauge })
    }

    /// The one of sizes that is this one or comes closest to it, if any is alike.
    pub(crate) fn nearest(self, sizes: &[Self]) -> Option<Self> {
        let known = sizes.iter().map(|size| (self.difference(*size), *size));
        let alike = known.filter(|(difference, _)| *difference <= SIZE_TOLERANCE);
        let nearest = alike.min_by(|(one, _), (other, _)| one.total_cmp(other));
        nearest.map(|(_, size)| size)
    }

    /// The larger of the shares by which scale and gauge differ.
    fn difference(self, other: Self) -> f64 {
        let share = |own: f64, other: f64| (own - other).abs() / own;
        let scale = share(self.scale.ratio(), other.scale.ratio());
        scale.max(share(self.gauge.millimetres(), other.gauge.millimetres()))
    }
}

impl FilterChoices {
    pub(crate) fn of(catalogue: &Catalogue) -> Self {
        let mut choices = Self::default();
        for article in catalogue.articles() {
            let size = TrackSize::of(article);
            if !choices.sizes.contains(&size) {
                choices.sizes.push(size);
            }
            for number in &article.numbers {
                if !choices.brands.contains(&number.brand) {
                    choices.brands.push(number.brand.clone());
                }
            }
        }
        choices.sizes.sort_by(|one, other| {
            let by_scale = one.scale.ratio().total_cmp(&other.scale.ratio());
            by_scale.then(other.gauge.total_cmp(&one.gauge))
        });
        choices
            .brands
            .sort_by_cached_key(|brand| brand.to_lowercase());
        choices
    }
}

impl Filter {
    /// The articles that match, sorted by brand and number.
    pub(crate) fn find(&self, catalogue: &Catalogue) -> Vec<Arc<Article>> {
        let text = self.text.to_lowercase();
        let words: Vec<_> = text.split_whitespace().collect();
        let matching = catalogue.articles().filter(|article| {
            let has_size = self.size.is_none_or(|size| size == TrackSize::of(article));
            let mut brands = article.numbers.iter().map(|number| &number.brand);
            let has_brand = |brand| brands.any(|one| one == brand);
            has_size && self.brand.as_ref().is_none_or(has_brand) && has_words(article, &words)
        });
        let mut found: Vec<_> = matching.map(Arc::clone).collect();
        found.sort_by(|one, other| order(one).cmp(&order(other)));
        found
    }
}

fn order(article: &Article) -> Option<(&str, &str)> {
    let number = article.number()?;
    Some((&number.brand, &number.number))
}

fn has_words(article: &Article, words: &[&str]) -> bool {
    if words.is_empty() {
        return true;
    }
    let numbers = article.numbers.iter();
    let texts = numbers.flat_map(|number| [&number.number, &number.brand]);
    let texts: Vec<_> = texts
        .chain(article.names.values())
        .map(|text| text.to_lowercase())
        .collect();
    let stands = |word: &&str| texts.iter().any(|text| text.contains(word));
    words.iter().all(stands)
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::ArticleId;
    use spwk_catalogue::api::ArticleNumber;
    use spwk_catalogue::api::ImportedSet;
    use spwk_catalogue::api::Measures;
    use spwk_catalogue::api::NumberStatus;
    use spwk_catalogue::api::Origin;
    use spwk_catalogue::api::ThirdPartySource;
    use spwk_catalogue::api::TrackArticle;
    use spwk_catalogue::api::Value;

    use super::*;

    const fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    fn size(ratio: f64, gauge: f64) -> TrackSize {
        TrackSize {
            scale: Scale::new(ratio).unwrap(),
            gauge: mm(gauge),
        }
    }

    fn catalogue() -> Catalogue {
        let source = ThirdPartySource {
            tool: "XTrackCAD".to_owned(),
            collection: "Example".to_owned(),
            licence: None,
            version: "1".to_owned(),
        };
        let article = |(brand, number, name, size): (&str, &str, &str, TrackSize)| {
            let length = Value::plain(mm(100.0));
            let measures = Measures::Straight { length };
            Article {
                id: ArticleId::imported(&[brand, number]),
                numbers: vec![ArticleNumber {
                    brand: brand.to_owned(),
                    number: number.to_owned(),
                    status: NumberStatus::Current,
                }],
                names: [("und".to_owned(), name.to_owned())].into(),
                origin: Origin::ThirdParty(source.clone()),
                replaced_by: None,
                sources: Vec::new(),
                track: TrackArticle::derived(size.scale, size.gauge, measures).unwrap(),
            }
        };
        let articles = [
            ("Zeta", "S1", "Straight long", size(87.0, 16.5)),
            ("Alpha", "S2", "Straight short", size(87.0, 16.5)),
            ("Alpha", "K9", "Curve", size(87.0, 12.0)),
            ("Alpha", "N5", "Straight", size(160.0, 9.0)),
        ];
        let set = ImportedSet::new(source.clone(), articles.map(article));
        Catalogue::of(vec![Arc::new(set)])
    }

    fn found(filter: &Filter) -> Vec<String> {
        let articles = filter.find(&catalogue());
        let numbers = articles.iter().filter_map(|article| article.number());
        numbers.map(|number| number.number.clone()).collect()
    }

    #[test]
    fn every_part_of_the_filter_has_to_match() {
        let all = Filter::default();
        assert_eq!(found(&all), ["K9", "N5", "S2", "S1"]);
        let of_size = Filter {
            size: Some(size(87.0, 16.5)),
            ..Filter::default()
        };
        assert_eq!(found(&of_size), ["S2", "S1"]);
        let of_brand = Filter {
            brand: Some("Alpha".to_owned()),
            ..of_size
        };
        assert_eq!(found(&of_brand), ["S2"]);
    }

    #[test]
    fn every_word_is_looked_for_in_number_name_and_brand() {
        for (text, expected) in [
            ("straight", vec!["N5", "S2", "S1"]),
            ("  ALPHA  straight ", vec!["N5", "S2"]),
            ("s1", vec!["S1"]),
            ("curve zeta", vec![]),
        ] {
            let filter = Filter {
                text: text.to_owned(),
                ..Filter::default()
            };
            assert_eq!(found(&filter), expected, "{text}");
        }
    }

    #[test]
    fn the_choices_are_what_the_articles_have() {
        let choices = FilterChoices::of(&catalogue());
        let sizes = [size(87.0, 16.5), size(87.0, 12.0), size(160.0, 9.0)];
        assert_eq!(choices.sizes, sizes);
        assert_eq!(choices.brands, ["Alpha", "Zeta"]);
    }

    #[test]
    fn the_size_of_the_project_finds_articles_that_round_differently() {
        let sizes = [size(87.1, 16.5), size(87.1, 12.0), size(76.2, 16.5)];
        for (project, expected) in [
            (size(87.0, 16.5), Some(sizes[0])),
            (size(87.1, 16.5354), Some(sizes[0])),
            (size(87.0, 12.0), Some(sizes[1])),
            (size(87.0, 9.0), None),
        ] {
            assert_eq!(project.nearest(&sizes), expected, "{project:?}");
        }
        let both = [size(87.1, 16.5), size(87.0, 16.5)];
        assert_eq!(size(87.0, 16.5).nearest(&both), Some(both[1]));
    }
}
