// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that asks what is exported and how (design system 12 §3, 17 §4).

mod formulas;
mod losses;
mod page_fields;
mod pictures;
mod preview;
mod preview_images;
mod printed;

pub(crate) use self::preview_images::PreviewImages;

use std::sync::Arc;

use eframe::egui::Ui;
use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Catalogue;
use spwk_document::api::Date;
use spwk_document::api::PageFormat;
use spwk_document::api::PixelDensity;
use spwk_document_builder::api::PlanColours;
use spwk_document_builder::api::PlanNotes;
use spwk_document_builder::api::PlanStyle;
use spwk_image_decoder::api::Thumbnail;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::DataPolicy;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_ports_interchange::api::FindingPolicy;
use spwk_ports_interchange::api::PageCount;
use spwk_ports_platform::api::Marked;
use spwk_prices::api::PriceList;
use spwk_project::api::Command as Edit;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::TextField;

use crate::choice::Choice;
use crate::dialog_columns;
use crate::dialog_columns::DialogSide;
use crate::export_dialog::formulas::Formulas;
use crate::export_dialog::losses::Losses;
use crate::export_dialog::pictures::Descriptions;
use crate::export_dialog::printed::PrintJob;
use crate::export_dialog::printed::Printed;
use crate::exporters::Exporters;
use crate::exporters::Format;
use crate::project_desk::ExportJob;

/// What the dialog shows and with what.
#[derive(Clone, Copy)]
pub(crate) struct ExportContext<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) lengths: LengthUnit,
    pub(crate) project: &'a Arc<Project>,
    pub(crate) catalogue: &'a Catalogue,
    pub(crate) prices: &'a Arc<PriceList>,
    /// The list that the user has opened from a file.
    pub(crate) listed: Option<&'a Arc<ListedParts>>,
    pub(crate) exporters: &'a Exporters,
    pub(crate) today: Option<Date>,
    pub(crate) languages: &'a Languages,
}

impl<'a> ExportContext<'a> {
    /// What fields need to show themselves.
    const fn look(self) -> (&'a Kit, &'a Translator) {
        (self.kit, self.translator)
    }
}

/// What the user decided to export.
#[derive(Clone, Debug)]
pub(crate) struct Export {
    pub(crate) format: Format,
    pub(crate) job: ExportJob,
}

/// What the user has chosen so far.
#[derive(Debug)]
pub(crate) struct ExportDialog {
    content: ExportedContent,
    /// The place among the formats of the content.
    format: usize,
    page: PageFormat,
    density: PixelDensity,
    /// The chosen scale; the largest that fits takes its place where it does not.
    scale: Option<Scale>,
    colours: PlanColours,
    title: Option<String>,
    /// The tag of the language that the user chose in place of that of the window.
    language: Option<String>,
    /// Whether the images of the notes are on a plan of several pages.
    has_pictures: Marked,
    /// The exporter of the data that go into a document.
    data: Option<ComponentId>,
    descriptions: Descriptions,
    images: PreviewImages,
    shown_page: usize,
    /// The document as it is now; kept, since every frame shows it.
    printed: Option<Printed>,
    /// What the chosen format loses; kept, since every frame shows it.
    losses: Option<Losses>,
    /// What of the file a spreadsheet program could compute; kept for the same reason.
    formulas: Option<Formulas>,
}

impl ExportDialog {
    pub(crate) fn new(exporters: &Exporters) -> Self {
        let first = exporters.contents(None).first().copied();
        Self {
            content: first.unwrap_or(ExportedContent::TrackPlan),
            format: 0,
            page: PageFormat::default(),
            density: PixelDensity::default(),
            scale: None,
            colours: PlanColours::default(),
            title: None,
            language: None,
            has_pictures: Marked::Yes,
            data: None,
            descriptions: Descriptions::default(),
            images: PreviewImages::default(),
            shown_page: 0,
            printed: None,
            losses: None,
            formulas: None,
        }
    }

    /// Shows the dialog until the user decides.
    pub(crate) fn show(&mut self, ui: &Ui, context: ExportContext<'_>) -> DialogOutcome<Export> {
        let translator = context.translator;
        let title = translator.text(MessageId::new("export-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let choose_file = translator.text(MessageId::new("export-choose-file"));
        let outcome = Dialog::new("export", &title, &cancel)
            .kind(DialogKind::Preview)
            .action(ActionKind::Default, &choose_file, ())
            .show(ui, context.kit, |ui| {
                dialog_columns::show(ui, context.kit, |ui, side| match side {
                    DialogSide::Choices => self.choices(ui, context),
                    DialogSide::Preview => self.preview(ui, context, ui.available_width()),
                });
            });
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            // A refused choice opens the dialog anew, with the focus on its first field.
            DialogOutcome::Chosen(()) => {
                ui.request_repaint();
                self.export(context)
                    .map_or(DialogOutcome::Open, DialogOutcome::Chosen)
            }
        }
    }

    fn choices(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let translator = context.translator;
        let text = |id| translator.text(id).into_owned();
        self.title_field(ui, context);
        self.descriptions(ui, context);
        let contents = context.exporters.contents(context.listed);
        let contents = contents
            .into_iter()
            .map(|one| (text(content_name(one)), one));
        let label = MessageId::new("export-what");
        if let Some(content) = Choice::new(label).show(ui, context.look(), contents, self.content) {
            self.content = content;
            self.format = 0;
            self.data = None;
            self.shown_page = 0;
        }
        let formats = context.exporters.formats(self.content);
        let hint = formats.get(self.format).map(|one| text(one.description()));
        let names = formats.iter().enumerate();
        let names = names.map(|(place, one)| (text(one.name()), place));
        let label = MessageId::new("export-format");
        if let Some(format) =
            Choice::new(label)
                .hint(hint.as_deref())
                .show(ui, context.look(), names, self.format)
        {
            self.format = format;
        }
        self.language_field(ui, context);
        self.data_field(ui, context);
        self.formulas(ui, context);

        if let Some(Format::Document(_)) = self.format(context.exporters) {
            self.paper(ui, context);
            if self.content == ExportedContent::TrackPlan {
                self.plan(ui, context);
            }
        }
    }

    /// Asks for the title that the Project lacks (ADR-0013 rule 9).
    fn title_field(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let Some(Format::Document(exporter)) = self.format(context.exporters) else {
            return;
        };
        if !context.project.settings().title().trim().is_empty() {
            return;
        }
        let translator = context.translator;
        let label = translator.text(MessageId::new("export-document-title"));
        let hint = translator.text(MessageId::new("export-title-advised"));
        let needed = translator.text(MessageId::new("export-title-needed"));
        let shown = self.title.as_deref().unwrap_or_default();
        let is_refused = shown.trim().is_empty() && exporter.findings == FindingPolicy::Refuse;
        let field = TextField::new("title", &label)
            .hint(&hint)
            .error(is_refused.then_some(needed.as_ref()));
        if let Some(title) = field.show(ui, context.kit, shown) {
            self.title = Some(title);
        }
    }

    /// Asks for what stands for the images on the plan (ADR-0013 rule 9).
    fn descriptions(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        if let Some(Format::Document(exporter)) = self.format(context.exporters)
            && self.notes(exporter.pages) == PlanNotes::WithPictures
            && self.content == ExportedContent::TrackPlan
        {
            let is_needed = match exporter.findings {
                FindingPolicy::Refuse => Marked::Yes,
                FindingPolicy::Write => Marked::No,
            };
            self.descriptions.fields(ui, context, is_needed);
        }
    }

    /// The language of what is exported, which need not be that of the window.
    fn language_field(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let format = self.format(context.exporters);
        if !format.is_some_and(Format::has_language) {
            return;
        }
        let languages = context.languages.iter();
        let names = languages.map(|one| (one.native_name().to_owned(), one.tag()));
        let chosen = self.language(context);
        let label = MessageId::new("export-language");
        if let Some(tag) = Choice::new(label).show(ui, context.look(), names, chosen) {
            self.language = Some(tag.to_owned());
        }
    }

    fn language<'a>(&'a self, context: ExportContext<'a>) -> &'a str {
        let chosen = self.language.as_deref();
        chosen.unwrap_or_else(|| context.translator.tag())
    }

    /// Asks for the data that the file is to hold beside its pages (ADR-0013 rule 3).
    fn data_field(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let offered = self.offered_data(context.exporters);
        if offered.is_empty() {
            return;
        }
        let text = |id| context.translator.text(id).into_owned();
        let none = (text(MessageId::new("export-data-none")), None);
        let formats = offered.iter().map(|one| one.component);
        let formats = formats.map(|one| (text(one.name), Some(one.id)));
        let options = std::iter::once(none).chain(formats);
        let hint = text(MessageId::new("export-data-hint"));
        let field = Choice::new(MessageId::new("export-data")).hint(Some(&hint));
        if let Some(data) = field.show(ui, context.look(), options, self.data) {
            self.data = data;
        }
    }

    /// The exporters whose file can go into the chosen format.
    fn offered_data(&self, exporters: &Exporters) -> Vec<ExporterDescriptor> {
        match self.format(exporters) {
            Some(Format::Document(one)) if one.data == DataPolicy::Embed => {
                exporters.data(self.content)
            }
            _ => Vec::new(),
        }
    }

    /// How a format with `pages` shows the notes on a plan.
    const fn notes(&self, pages: PageCount) -> PlanNotes {
        match (pages, self.has_pictures) {
            (PageCount::Any, Marked::Yes) => PlanNotes::WithPictures,
            (PageCount::Any, Marked::No) => PlanNotes::Listed,
            (PageCount::One, _) => PlanNotes::LeftOut,
        }
    }

    fn format(&self, exporters: &Exporters) -> Option<Format> {
        exporters.formats(self.content).get(self.format).copied()
    }

    /// The document that is printed now.
    fn printed(&mut self, context: ExportContext<'_>) -> Option<&Printed> {
        self.print(context);
        self.printed.as_ref()
    }

    /// Prints the document again if a choice or the Project has changed.
    fn print(&mut self, context: ExportContext<'_>) {
        let kept = self.printed.take();
        let Some(Format::Document(exporter)) = self.format(context.exporters) else {
            return;
        };
        let job = PrintJob {
            project: Arc::clone(context.project),
            prices: Arc::clone(context.prices),
            listed: context.listed.map(Arc::clone),
            content: self.content,
            language: self.language(context).to_owned(),
            page: self.page,
            density: self.density,
            scale: self.scale,
            pages: exporter.pages,
            style: PlanStyle {
                colours: self.colours,
                notes: self.notes(exporter.pages),
            },
            title: self.title.clone(),
            descriptions: self.descriptions.clone(),
        };
        let kept = kept.filter(|kept| kept.job == job);
        let printed = kept.unwrap_or_else(|| Printed::new(job, context));
        let pages = printed.layout.as_ref().map_or(0, |one| one.pages.len());
        self.shown_page = self.shown_page.min(pages.saturating_sub(1));
        self.printed = Some(printed);
    }

    /// What is exported, unless something is missing that the format demands.
    fn export(&mut self, context: ExportContext<'_>) -> Option<Export> {
        let data = self.data;
        let listed = context.listed.map_or_default(Arc::clone);
        let format = self.format(context.exporters)?;
        let job = match format {
            Format::Project(exporter) => ExportJob::Project {
                exporter: exporter.component.id,
                language: self.language(context).to_owned(),
                listed,
            },
            Format::Document(exporter) => {
                let printed = self.printed(context)?;
                printed.layout.as_ref()?;
                let document = printed.document.as_ref()?;
                let is_open = !document.check().is_empty();
                if exporter.findings == FindingPolicy::Refuse && is_open {
                    return None;
                }
                ExportJob::Document {
                    exporter: exporter.component.id,
                    document: Arc::clone(document),
                    data: data.filter(|_| exporter.data == DataPolicy::Embed),
                    listed,
                }
            }
        };
        Some(Export { format, job })
    }

    /// The edits by which `project` keeps what the user entered for this and every later export.
    pub(crate) fn edits(&self, project: &Project) -> Vec<Edit> {
        let title = self.title.clone();
        let title = title.filter(|title| !title.trim().is_empty());
        let settings = title.and_then(|title| project.settings().clone().with_title(title).ok());
        let mut edits: Vec<Edit> = settings.map(Edit::ChangeSettings).into_iter().collect();
        edits.extend(self.descriptions.edits(project));
        edits
    }

    /// The images that the preview needs, each once.
    pub(crate) fn take_wanted_images(&mut self) -> Vec<Attachment> {
        self.images.take_wanted()
    }

    /// Takes over an image for the preview, or `None` for one that cannot be read.
    pub(crate) fn receive_image(&mut self, hash: ContentHash, image: Option<Arc<Thumbnail>>) {
        self.images.receive(hash, image);
    }
}

const fn content_name(content: ExportedContent) -> MessageId {
    match content {
        ExportedContent::TrackPlan => MessageId::new("export-track-plan"),
        ExportedContent::PartsList => MessageId::new("export-parts-list"),
        ExportedContent::ListedParts => MessageId::new("export-listed-parts"),
        ExportedContent::PartsComparison => MessageId::new("export-parts-comparison"),
    }
}
