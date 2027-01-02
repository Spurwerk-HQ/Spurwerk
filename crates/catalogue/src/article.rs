// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Articles.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use crate::computed_geometry::MeasuresError;
use crate::ids::ArticleId;
use crate::ids::TrackSystemId;
use crate::measures::Measures;
use crate::names;
use crate::origin::Origin;
use crate::source::DataSource;
use crate::track_geometry::TrackGeometry;
use crate::value::Evidence;

/// Whether an article still carries a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberStatus {
    /// The article is sold under the number.
    Current,
    /// The article was sold under the number.
    Former,
}

/// A number of an article under one brand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleNumber {
    /// The brand on the packaging.
    pub brand: String,
    /// The number as the brand writes it.
    pub number: String,
    /// Whether it is still in use.
    pub status: NumberStatus,
}

/// A product in the Catalogue.
#[derive(Clone, Debug, PartialEq)]
pub struct Article {
    /// The ID that never changes.
    pub id: ArticleId,
    /// Its numbers, the preferred one first.
    pub numbers: Vec<ArticleNumber>,
    /// Its names by language tag.
    pub names: BTreeMap<String, String>,
    /// Where it comes from.
    pub origin: Origin,
    /// What makes it track.
    pub track: TrackArticle,
    /// The article that took its place in the range.
    pub replaced_by: Option<ArticleId>,
    /// What its values rest on, shared with the other articles of a data set.
    pub sources: Vec<Arc<DataSource>>,
}

impl Article {
    /// The number to show, the first current one if there is any.
    #[must_use]
    pub fn number(&self) -> Option<&ArticleNumber> {
        self.numbers
            .iter()
            .find(|number| number.status == NumberStatus::Current)
            .or_else(|| self.numbers.first())
    }

    /// The name in `language`, in English or in any language, in this order.
    #[must_use]
    pub fn name(&self, language: &str) -> Option<&str> {
        names::in_language(&self.names, language)
    }

    /// The source to which `evidence` refers.
    #[must_use]
    pub fn source(&self, evidence: &Evidence) -> Option<&DataSource> {
        let mut sources = self.sources.iter().map(AsRef::as_ref);
        sources.find(|source| source.key == evidence.source)
    }

    /// Whether every source that a value refers to is among its sources.
    #[must_use]
    pub fn knows_its_sources(&self) -> bool {
        self.evidence()
            .all(|evidence| self.source(evidence).is_some())
    }

    /// The evidence of its values.
    pub fn evidence(&self) -> impl Iterator<Item = &Evidence> {
        let measures = self.track.measures.list().into_iter();
        let geometry = match &self.track.geometry_origin {
            GeometryOrigin::Derived => None,
            GeometryOrigin::Stated(evidence) => evidence.as_ref(),
        };
        let measures = measures.filter_map(|(_, measure)| measure.evidence());
        measures.chain(geometry)
    }

    /// Whether every known value says what it rests on.
    pub(crate) fn is_evident(&self) -> bool {
        let measures = self.track.measures.list();
        let has_measures = measures.iter().all(|(_, measure)| measure.is_evident());
        has_measures && self.track.geometry_origin != GeometryOrigin::Stated(None)
    }
}

/// The track of an article.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackArticle {
    /// The scale it is made for.
    pub scale: Scale,
    /// The distance between the rails.
    pub gauge: Length,
    /// The track systems that it fits; imports name none.
    pub systems: Vec<TrackSystemId>,
    /// The maker's measures.
    pub measures: Measures,
    /// The shape that the plan shows.
    pub geometry: TrackGeometry,
    /// Where the shape comes from.
    pub geometry_origin: GeometryOrigin,
}

/// Where the geometry of an article comes from (ADR-0054 rule 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeometryOrigin {
    /// It is the one that the measures fix.
    Derived,
    /// A source of its own states it; the user's entries and imports may leave that out.
    Stated(Option<Evidence>),
}

impl TrackArticle {
    /// Track with the geometry that its measures fix.
    ///
    /// # Errors
    ///
    /// The error says why the measures give no geometry.
    pub fn derived(scale: Scale, gauge: Length, measures: Measures) -> Result<Self, MeasuresError> {
        Ok(Self {
            scale,
            gauge,
            systems: Vec::new(),
            geometry: measures.geometry()?,
            geometry_origin: GeometryOrigin::Derived,
            measures,
        })
    }
}
