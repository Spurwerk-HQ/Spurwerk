// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A document as the choices of the dialog make it.

use std::sync::Arc;

use spwk_document::api::Argument;
use spwk_document::api::Document;
use spwk_document::api::Edition;
use spwk_document::api::PageFormat;
use spwk_document::api::PixelDensity;
use spwk_document::api::Text;
use spwk_document_builder::api::DocumentRequest;
use spwk_document_builder::api::PlanNotes;
use spwk_document_builder::api::PlanOptions;
use spwk_document_builder::api::PlanScale;
use spwk_document_builder::api::PlanStyle;
use spwk_document_builder::api::listed_parts;
use spwk_document_builder::api::parts_comparison;
use spwk_document_builder::api::parts_list;
use spwk_document_builder::api::plan_scales;
use spwk_document_builder::api::track_plan;
use spwk_document_layout::api::Layout;
use spwk_document_layout::api::LayoutError;
use spwk_document_layout::api::Wording;
use spwk_document_layout::api::lay_out_in_own_language;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::PageCount;
use spwk_prices::api::PriceList;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;

use crate::export_dialog::ExportContext;
use crate::export_dialog::pictures::Descriptions;

/// What a document is made of.
#[derive(Clone, Debug)]
pub(super) struct PrintJob {
    pub(super) project: Arc<Project>,
    pub(super) prices: Arc<PriceList>,
    /// The list that the user has opened from a file.
    pub(super) listed: Option<Arc<ListedParts>>,
    pub(super) content: ExportedContent,
    /// The tag of the language of the document.
    pub(super) language: String,
    pub(super) page: PageFormat,
    pub(super) edition: Edition,
    pub(super) density: PixelDensity,
    pub(super) scale: Option<Scale>,
    /// How many pages the file can hold.
    pub(super) pages: PageCount,
    pub(super) style: PlanStyle,
    /// Stands on the document in place of the title of the Project.
    pub(super) title: Option<String>,
    pub(super) sheet_title: Option<String>,
    /// What stands for images that the Project does not describe.
    pub(super) descriptions: Descriptions,
}

impl PrintJob {
    /// `document` with what the user chose for every kind of content.
    fn finish(&self, mut document: Document) -> Document {
        document.edition = self.edition;
        document.density = self.density;
        if let Some(title) = &self.title {
            document.title.clone_from(title);
        }
        if self.style.notes == PlanNotes::WithPictures {
            self.descriptions.describe(&mut document, &self.project);
        }
        if document.has_drawing_title() {
            document.sheet_title.clone_from(&self.sheet_title);
        }
        document
    }
}

impl PartialEq for PrintJob {
    /// The same state of the Project, of the prices and of the opened list is the same object.
    fn eq(&self, other: &Self) -> bool {
        let choices = |one: &Self| {
            let paper = (one.page, one.edition, one.density, one.pages);
            (one.content, paper, one.scale, one.style)
        };
        let list = |one: &Self| one.listed.as_ref().map(Arc::as_ptr);
        Arc::ptr_eq(&self.project, &other.project)
            && list(self) == list(other)
            && Arc::ptr_eq(&self.prices, &other.prices)
            && choices(self) == choices(other)
            && self.title == other.title
            && self.sheet_title == other.sheet_title
            && self.language == other.language
            && self.descriptions == other.descriptions
    }
}

/// A document with its pages.
#[derive(Debug)]
pub(super) struct Printed {
    pub(super) job: PrintJob,
    /// The document, or `None` if the plan is larger than its paper.
    pub(super) document: Option<Arc<Document>>,
    /// The scales in which the plan can be drawn on its paper.
    pub(super) scales: Vec<PlanScale>,
    /// The pages or the reason why the document cannot be laid out.
    pub(super) layout: Result<Layout, LayoutError>,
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
        let listed = job.listed.clone().unwrap_or_default();
        let document = match job.content {
            ExportedContent::PartsList => {
                let known = (context.catalogue, job.prices.as_ref());
                Some(parts_list(&job.project, known, &request))
            }
            ExportedContent::ListedParts => Some(listed_parts(&job.project, &listed, &request)),
            ExportedContent::PartsComparison => {
                let known = (context.catalogue, listed.as_ref());
                Some(parts_comparison(&job.project, known, &request))
            }
            ExportedContent::TrackPlan => {
                scales = plan_scales(&job.project, job.page, job.style);
                if job.pages == PageCount::One {
                    scales.retain(|scale| scale.pages == 1);
                }
                let options = PlanOptions {
                    scale: scale_of(&scales, job.scale),
                    style: job.style,
                };
                let plan = track_plan(&job.project, &request, options);
                plan.filter(|plan| plan.scale.is_none() || !scales.is_empty())
            }
        };
        let document = document.map(|document| job.finish(document));
        let layout = document.as_ref().ok_or(LayoutError::FigureTooLarge);
        let layout = layout.and_then(|one| lay_out_in_own_language(one, context.languages));
        Self {
            job,
            document: document.map(Arc::new),
            scales,
            layout,
        }
    }
}

/// The chosen scale if it is offered, else the largest in which the plan fits on one page, else
/// the one that needs the least paper.
fn scale_of(offered: &[PlanScale], chosen: Option<Scale>) -> Scale {
    let mut scales = offered.iter();
    let found = scales.find(|one| Some(one.scale) == chosen);
    let whole = || offered.iter().find(|one| one.pages == 1);
    let found = found.or_else(whole).or(offered.last());
    found.map_or(Scale::FULL_SIZE, |found| found.scale)
}

/// How the user reads the size of `page` in pixels, such as "3,508 × 2,480 pixels".
pub(super) fn picture_size(
    density: PixelDensity,
    page: PageFormat,
    context: ExportContext<'_>,
) -> String {
    let [width, height] = density.size(page).map(|count| {
        let count = usize::try_from(count).unwrap_or(usize::MAX);
        Argument::Count(count)
    });
    let sides = vec![("width", width), ("height", height)];
    let text = Text::Message(MessageId::new("export-pixels"), sides);
    Wording::new(context.translator, context.lengths).words(&text)
}

/// How the user reads `scale`, such as "1:10" or "1:5 on 7 pages".
pub(super) fn scale_name(scale: PlanScale, context: ExportContext<'_>) -> String {
    let ratio = ("ratio", Argument::Scale(scale.scale));
    let text = if scale.pages == 1 {
        Text::Message(MessageId::new("export-scale-ratio"), vec![ratio])
    } else {
        let pages = ("pages", Argument::Count(scale.pages));
        let id = MessageId::new("export-scale-ratio-on-pages");
        Text::Message(id, vec![ratio, pages])
    };
    Wording::new(context.translator, context.lengths).words(&text)
}
