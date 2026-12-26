// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts of the core: their names, their versions and their JSON.

use serde::Serialize;
use serde::de::DeserializeOwned;
use spwk_catalogue::api::ArticleId;
use spwk_format_article::api::Invalid;
use spwk_ports_storage::api::PartName;
use spwk_ports_storage::api::WriteError;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_track::api::TrackPlan;

use crate::parts::articles::ArticlesPart;
use crate::parts::settings::ProjectPart;
use crate::parts::track::TrackPart;
use spwk_format_container::api::History;

mod anchor;
pub(crate) mod articles;
mod drawing;
mod drawing_look;
mod height;
mod id;
mod imported;
mod note_file;
mod purpose;
pub(crate) mod settings;
pub(crate) mod track;

/// The settings of the Project.
pub const PROJECT: PartName = PartName::new("project");
/// The articles that the Project uses.
pub const ARTICLES: PartName = PartName::new("articles");
/// The track plan.
pub const TRACK: PartName = PartName::new("track");

/// The files that notes name, which are no part of their own in the file.
pub const ATTACHMENTS: PartName = PartName::new("attachments");

/// The parts of the core in the order of the file.
pub(crate) const CORE: [PartName; 3] = [PROJECT, ARTICLES, TRACK];

/// How each part of the core came to its present schema version, in the order of [`CORE`].
pub(crate) const HISTORIES: Histories = [History::new(&[]), History::new(&[]), History::new(&[])];

/// One history for each part of the core.
pub(crate) type Histories = [History; CORE.len()];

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
