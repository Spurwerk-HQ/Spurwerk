// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts of the core: their names, their versions and their JSON.

use serde::Serialize;
use serde::de::DeserializeOwned;
use spwk_catalogue::api::ArticleId;
use spwk_ports_storage::api::PartName;
use spwk_ports_storage::api::WriteError;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_track::api::TrackPlan;

use crate::parts::articles::ArticlesPart;
use crate::parts::settings::ProjectPart;
use crate::parts::track::TrackPart;

pub(crate) mod articles;
pub(crate) mod geometry;
pub(crate) mod list;
pub(crate) mod measures;
pub(crate) mod settings;
pub(crate) mod tagged;
pub(crate) mod track;
pub(crate) mod values;

/// The settings of the Project.
pub const PROJECT: PartName = PartName::new("project");
/// The articles that the Project uses.
pub const ARTICLES: PartName = PartName::new("articles");
/// The track plan.
pub const TRACK: PartName = PartName::new("track");

/// The version of the schema of every part of the core.
pub(crate) const SCHEMA_VERSION: u32 = 1;

/// The parts of the core in the order of the file.
pub(crate) const CORE: [PartName; 3] = [PROJECT, ARTICLES, TRACK];

/// The value of a part breaks its schema or contradicts another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a part breaks its schema")]
pub(crate) struct Invalid;

/// The JSON of every part of `project` in the order of [`CORE`].
pub(crate) fn write(project: &Project) -> Result<[Vec<u8>; 3], WriteError> {
    let settings = ProjectPart::from(project.settings());
    let articles = ArticlesPart::of(project.used_articles());
    let track = TrackPart::from(project.track());
    Ok([json(&settings)?, json(&articles)?, json(&track)?])
}

fn json(part: &impl Serialize) -> Result<Vec<u8>, WriteError> {
    serde_json::to_vec(part).or(Err(WriteError::Unwritable))
}

fn parsed<T: DeserializeOwned>(json: &[u8]) -> Result<T, Invalid> {
    serde_json::from_slice(json).or(Err(Invalid))
}

/// The settings of the part `project`.
pub(crate) fn read_settings(json: &[u8]) -> Result<ProjectSettings, Invalid> {
    parsed::<ProjectPart>(json)?.try_into()
}

/// The articles of the part `articles`.
pub(crate) fn read_articles(json: &[u8]) -> Result<Vec<ArticleUse>, Invalid> {
    parsed::<ArticlesPart>(json)?.into_uses()
}

/// The plan of the part `track`, whose pieces take their shapes from `articles`.
pub(crate) fn read_track(json: &[u8], articles: &[ArticleUse]) -> Result<TrackPlan, Invalid> {
    parsed::<TrackPart>(json)?.into_plan(articles)
}

/// The IDs of the articles that the pieces of `plan` use.
pub(crate) fn articles_of(plan: &TrackPlan) -> impl Iterator<Item = ArticleId> {
    plan.pieces().filter_map(|piece| piece.source.article())
}
