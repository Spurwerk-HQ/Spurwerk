// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Putting a Project together from what can be read of its file.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_attachment::api::Attachment;
use spwk_format_article::api::Invalid;
use spwk_format_container::api::PartContents;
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

/// The attachments by the names of their entries, without those that are damaged.
pub(crate) type Attachments = BTreeMap<ContentHash, Option<Attachment>>;

/// Puts the Project together from the parts that can be read and names the others.
pub(crate) fn assemble(
    contents: &PartContents,
    attachments: Attachments,
) -> (Project, Vec<PartReport>) {
    let mut reports = Vec::new();
    let settings = contents.read_part(PROJECT, &mut reports, parts::read_settings);
    let articles = contents.read_part(ARTICLES, &mut reports, parts::read_articles);
    let has_articles = articles.is_some();
    let mut articles = articles.unwrap_or_default();
    let listed: BTreeSet<_> = articles.iter().map(ArticleUse::id).collect();
    let plan = contents.read_part(TRACK, &mut reports, |json| {
        let plan = parts::read_track(json, &articles)?;
        if has_articles && !parts::articles_of(&plan).all(|id| listed.contains(&id)) {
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
