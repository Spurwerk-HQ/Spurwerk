// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Data sets of the project's own data.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use crate::article::Article;
use crate::article::ArticleNumber;
use crate::article::NumberStatus;
use crate::ids::ArticleId;
use crate::ids::DataSetId;
use crate::ids::TrackSystemId;
use crate::measures_check::GeometryFault;
use crate::source::DataSource;
use crate::track_system::TrackSystem;
use crate::value::Evidence;

/// The languages in which every published article has a name (ADR-0054 rule 9).
const LANGUAGES: [&str; 2] = ["de", "en"];

/// What a data set of one company holds.
#[derive(Clone, Debug, PartialEq)]
pub struct PublishedParts {
    /// The ID of the data set.
    pub id: DataSetId,
    /// The company that the data are about.
    pub company: String,
    /// The licence of the data as an SPDX expression.
    pub licence: String,
    /// The day on which the range of the company was last compared with the data, as RFC 3339
    /// writes a date.
    pub range_checked: Option<String>,
    /// What the values rest on.
    pub sources: Vec<Arc<DataSource>>,
    /// The track systems of the company.
    pub systems: Vec<TrackSystem>,
    /// The articles of the company.
    pub articles: Vec<Article>,
}

/// The articles of one company, which contradict each other nowhere (ADR-0054 rules 2, 4 and 5).
#[derive(Clone, Debug, PartialEq)]
pub struct PublishedSet {
    id: DataSetId,
    company: String,
    licence: String,
    range_checked: Option<String>,
    sources: Vec<Arc<DataSource>>,
    systems: BTreeMap<TrackSystemId, Arc<TrackSystem>>,
    articles: BTreeMap<ArticleId, Arc<Article>>,
}

/// Why a data set of our own data is refused. The texts name articles by their numbers.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum SetFault {
    /// Two entries have one ID.
    #[error("the ID {0} occurs twice")]
    RepeatedId(String),
    /// Two sources have one key.
    #[error("the source \"{0}\" occurs twice")]
    RepeatedSource(String),
    /// Two articles carry one current number of a brand.
    #[error("two articles carry the number {number} of {brand}")]
    RepeatedNumber {
        /// The brand.
        brand: String,
        /// The number.
        number: String,
    },
    /// A value refers to a source that the list does not hold.
    #[error("{entry}: the list of sources holds no \"{source_key}\"")]
    MissingSource {
        /// The article or track system.
        entry: String,
        /// The key of the source.
        source_key: String,
    },
    /// An article names a track system that the data set does not hold.
    #[error("{0}: a track system is missing")]
    MissingSystem(String),
    /// A value does not say what it rests on.
    #[error("{0}: a value has no source")]
    MissingEvidence(String),
    /// A name is missing in one of the languages of our own data.
    #[error("{entry}: there is no name in the language \"{language}\"")]
    MissingName {
        /// The article or track system.
        entry: String,
        /// The language tag.
        language: &'static str,
    },
    /// The geometry does not belong to the measures.
    #[error("{article}: {fault}")]
    Geometry {
        /// The article.
        article: String,
        /// What is wrong with it.
        fault: GeometryFault,
    },
}

impl PublishedSet {
    /// The data set with these parts.
    ///
    /// # Errors
    ///
    /// The fault says which entry occurs twice or refers to a missing one.
    pub fn new(parts: PublishedParts) -> Result<Self, SetFault> {
        let mut keys = BTreeSet::new();
        for source in &parts.sources {
            if !keys.insert(source.key.as_str()) {
                return Err(SetFault::RepeatedSource(source.key.clone()));
            }
        }
        let mut systems = BTreeMap::new();
        for system in parts.systems {
            let name = system.name(LANGUAGES[1]).unwrap_or_default();
            check_sources(name, system.evidence(), &keys)?;
            let id = system.id;
            if systems.insert(id, Arc::new(system)).is_some() {
                return Err(SetFault::RepeatedId(id.to_string()));
            }
        }
        let mut articles = BTreeMap::new();
        let mut numbers = BTreeSet::new();
        for article in parts.articles {
            let label = label(&article);
            check_sources(&label, article.evidence(), &keys)?;
            for ArticleNumber { brand, number, .. } in current(&article) {
                if !numbers.insert((brand.clone(), number.clone())) {
                    let (brand, number) = (brand.clone(), number.clone());
                    return Err(SetFault::RepeatedNumber { brand, number });
                }
            }
            if !article
                .track
                .systems
                .iter()
                .all(|id| systems.contains_key(id))
            {
                return Err(SetFault::MissingSystem(label));
            }
            let id = article.id;
            if articles.insert(id, Arc::new(article)).is_some() {
                return Err(SetFault::RepeatedId(id.to_string()));
            }
        }
        Ok(Self {
            id: parts.id,
            company: parts.company,
            licence: parts.licence,
            range_checked: parts.range_checked,
            sources: parts.sources,
            systems,
            articles,
        })
    }

    /// Everything that keeps the data set from being published: values without a source, missing
    /// names and geometry that does not belong to the measures. The program shows such a data set
    /// all the same.
    #[must_use]
    pub fn faults(&self) -> Vec<SetFault> {
        let mut faults = Vec::new();
        for system in self.systems.values() {
            let name = system.name(LANGUAGES[1]).unwrap_or_default();
            faults.extend(missing_names(name, &system.names));
            if !system.is_evident() {
                faults.push(SetFault::MissingEvidence(name.to_owned()));
            }
        }
        for article in self.articles.values() {
            let label = label(article);
            faults.extend(missing_names(&label, &article.names));
            if !article.is_evident() {
                faults.push(SetFault::MissingEvidence(label.clone()));
            }
            if let Err(fault) = article.track.check() {
                let article = label;
                faults.push(SetFault::Geometry { article, fault });
            }
        }
        faults
    }

    /// The ID.
    #[must_use]
    pub const fn id(&self) -> DataSetId {
        self.id
    }

    /// The company that the data are about.
    #[must_use]
    pub fn company(&self) -> &str {
        &self.company
    }

    /// The licence as an SPDX expression.
    #[must_use]
    pub fn licence(&self) -> &str {
        &self.licence
    }

    /// The day on which the range of the company was last compared with the data, as RFC 3339
    /// writes a date.
    #[must_use]
    pub fn range_checked(&self) -> Option<&str> {
        self.range_checked.as_deref()
    }

    /// What the values rest on.
    #[must_use]
    pub fn sources(&self) -> &[Arc<DataSource>] {
        &self.sources
    }

    /// The track systems in the order of their IDs.
    pub fn systems(&self) -> impl ExactSizeIterator<Item = &Arc<TrackSystem>> {
        self.systems.values()
    }

    /// The articles in the order of their IDs.
    pub fn articles(&self) -> impl ExactSizeIterator<Item = &Arc<Article>> {
        self.articles.values()
    }
}

/// How a fault names an article.
fn label(article: &Article) -> String {
    article.number().map_or_else(
        || article.id.to_string(),
        |number| format!("{} {}", number.brand, number.number),
    )
}

fn current(article: &Article) -> impl Iterator<Item = &ArticleNumber> {
    let numbers = article.numbers.iter();
    numbers.filter(|number| number.status == NumberStatus::Current)
}

fn check_sources<'a>(
    entry: &str,
    mut evidence: impl Iterator<Item = &'a Evidence>,
    keys: &BTreeSet<&str>,
) -> Result<(), SetFault> {
    match evidence.find(|evidence| !keys.contains(evidence.source.as_str())) {
        Some(missing) => Err(SetFault::MissingSource {
            entry: entry.to_owned(),
            source_key: missing.source.clone(),
        }),
        None => Ok(()),
    }
}

fn missing_names<'a>(
    entry: &'a str,
    names: &'a BTreeMap<String, String>,
) -> impl Iterator<Item = SetFault> + 'a {
    let missing = LANGUAGES.into_iter();
    let missing = missing.filter(|language| !names.contains_key(*language));
    missing.map(|language| SetFault::MissingName {
        entry: entry.to_owned(),
        language,
    })
}
