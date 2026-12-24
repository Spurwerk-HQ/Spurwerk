// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Putting a Project together from what can be read of its file.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_attachment::api::Attachment;
use spwk_format_article::api::Invalid;
use spwk_ports_storage::api::PartName;
use spwk_ports_storage::api::PartProblem;
use spwk_ports_storage::api::PartReport;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ContentHash;

use crate::parts;
use crate::parts::ARTICLES;
use crate::parts::ATTACHMENTS;
use crate::parts::PROJECT;
use crate::parts::TRACK;

/// The JSON of a part, or why it cannot be read.
pub(crate) type Content = Result<Vec<u8>, PartProblem>;

/// The attachments by the names of their entries, without those that are damaged.
pub(crate) type Attachments = BTreeMap<ContentHash, Option<Attachment>>;
/// Puts the Project together from the parts that can be read and names the others.
pub(crate) fn assemble(
    contents: &BTreeMap<PartName, Content>,
    newer: &[PartName],
    attachments: Attachments,
) -> (Project, Vec<PartReport>) {
    let mut reports = Vec::new();
    let settings = part(contents, newer, &mut reports, PROJECT, parts::read_settings);
    let articles = part(
        contents,
        newer,
        &mut reports,
        ARTICLES,
        parts::read_articles,
    );
    let has_articles = articles.is_some();
    let mut articles = articles.unwrap_or_default();
    let plan = part(contents, newer, &mut reports, TRACK, |json| {
        let plan = parts::read_track(json, &articles)?;
        let is_listed = |id| articles.iter().any(|article| article.id() == id);
        if has_articles && !parts::articles_of(&plan).all(is_listed) {
            return Err(Invalid);
        }
        if !plan.files().all(|file| attachments.contains_key(&file)) {
            return Err(Invalid);
        }
        Ok(plan)
    });
    let mut plan = plan.unwrap_or_default();
    let damaged = attachments.iter().filter(|(_, one)| one.is_none());
    let damaged: BTreeSet<_> = damaged.map(|(hash, _)| *hash).collect();
    if !damaged.is_empty() {
        plan = plan.without_files(&damaged);
        reports.push(PartReport {
            part: ATTACHMENTS,
            problem: PartProblem::Damaged,
        });
    }
    if !has_articles {
        articles.extend(parts::articles_of(&plan).map(ArticleUse::Lost));
    }
    let settings = settings.unwrap_or_default();
    let project = Project::from_parts(settings, articles, plan).unwrap_or_default();
    let attachments = attachments.into_values().flatten();
    (project.with_attachments(attachments), reports)
}

fn part<T>(
    contents: &BTreeMap<PartName, Content>,
    newer: &[PartName],
    reports: &mut Vec<PartReport>,
    name: PartName,
    read: impl FnOnce(&[u8]) -> Result<T, Invalid>,
) -> Option<T> {
    let problem = match contents.get(&name) {
        Some(Ok(json)) => match read(json) {
            Ok(part) => return Some(part),
            Err(Invalid) if newer.contains(&name) => PartProblem::Newer,
            Err(Invalid) => PartProblem::Damaged,
        },
        Some(Err(problem)) => *problem,
        None => PartProblem::Damaged,
    };
    reports.push(PartReport {
        part: name,
        problem,
    });
    None
}
