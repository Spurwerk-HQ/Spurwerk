// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A document as the choices of the dialog make it.

use std::sync::Arc;

use spwk_document::api::Argument;
use spwk_document::api::Document;
use spwk_document::api::PageFormat;
use spwk_document::api::Text;
use spwk_document_builder::api::DocumentRequest;
use spwk_document_builder::api::PlanNotes;
use spwk_document_builder::api::PlanOptions;
use spwk_document_builder::api::PlanStyle;
use spwk_document_builder::api::parts_list;
use spwk_document_builder::api::plan_scales;
use spwk_document_builder::api::track_plan;
use spwk_document_layout::api::Layout;
use spwk_document_layout::api::Wording;
use spwk_document_layout::api::lay_out_in_own_language;
use spwk_ports_interchange::api::ExportedContent;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;

use crate::export_dialog::ExportContext;
use crate::export_dialog::pictures::Descriptions;

/// What a document is made of.
#[derive(Clone, Debug)]
pub(super) struct PrintJob {
    pub(super) project: Arc<Project>,
    pub(super) content: ExportedContent,
    /// The tag of the language of the document.
    pub(super) language: String,
    pub(super) page: PageFormat,
    pub(super) scale: Option<Scale>,
    pub(super) style: PlanStyle,
    /// Stands on the document in place of the title of the Project.
    pub(super) title: Option<String>,
    /// What stands for images that the Project does not describe.
    pub(super) descriptions: Descriptions,
}

impl PartialEq for PrintJob {
    /// The same state of the Project is the same object.
    fn eq(&self, other: &Self) -> bool {
        let choices = |one: &Self| (one.content, one.page, one.scale, one.style);
        Arc::ptr_eq(&self.project, &other.project)
            && choices(self) == choices(other)
            && self.title == other.title
            && self.language == other.language
            && self.descriptions == other.descriptions
    }
}

/// A document with its pages.
#[derive(Debug)]
pub(super) struct Printed {
    pub(super) job: PrintJob,
    pub(super) document: Arc<Document>,
    /// The scales in which the plan fits on its paper.
    pub(super) scales: Vec<Scale>,
    /// The pages, or `None` if the plan is larger than its paper.
    pub(super) layout: Option<Layout>,
}

impl Printed {
    pub(super) fn new(job: PrintJob, context: ExportContext<'_>) -> Self {
        let request = DocumentRequest {
            language: job.language.clone(),
            lengths: context.lengths,
            date: context.today,
            page: job.page,
        };
        let mut scales = Vec::new();
        let mut document = match job.content {
            ExportedContent::PartsList => parts_list(&job.project, context.catalogue, &request),
            ExportedContent::TrackPlan => {
                scales = plan_scales(&job.project, job.page, job.style);
                let chosen = job.scale.filter(|scale| scales.contains(scale));
                let options = PlanOptions {
                    scale: chosen
                        .or(scales.first().copied())
                        .unwrap_or(Scale::FULL_SIZE),
                    style: job.style,
                };
                track_plan(&job.project, &request, options)
            }
        };
        if let Some(title) = &job.title {
            document.title.clone_from(title);
        }
        if job.style.notes == PlanNotes::WithPictures {
            job.descriptions.describe(&mut document, &job.project);
        }
        let fits = document.scale.is_none() || !scales.is_empty();
        let layout = fits.then(|| lay_out_in_own_language(&document, context.languages));
        let layout = layout.and_then(Result::ok);
        Self {
            job,
            document: Arc::new(document),
            scales,
            layout,
        }
    }
}

/// How the user reads `scale`, such as "1:10".
pub(super) fn scale_name(scale: Scale, context: ExportContext<'_>) -> String {
    let ratio = vec![("ratio", Argument::Scale(scale))];
    let text = Text::Message(MessageId::new("export-scale-ratio"), ratio);
    Wording::new(context.translator, context.lengths).words(&text)
}
