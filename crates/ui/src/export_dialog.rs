// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that asks what is exported and how (design system 12 §3, 17 §4).

mod printed;

use std::sync::Arc;

use eframe::egui::Ui;
use eframe::egui::Vec2;
use spwk_document::api::Date;
use spwk_document::api::ExportFinding;
use spwk_document::api::Orientation;
use spwk_document::api::PageFormat;
use spwk_document::api::Paper;
use spwk_document_builder::api::PlanColours;
use spwk_document_builder::api::PlanNotes;
use spwk_document_builder::api::PlanStyle;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::FindingPolicy;
use spwk_ports_interchange::api::PageCount;
use spwk_ports_platform::api::Marked;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MIN_DIALOG_WIDTH;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::TextField;

use crate::choice::Choice;
use crate::export_dialog::printed::PrintJob;
use crate::export_dialog::printed::Printed;
use crate::exporters::Exporters;
use crate::exporters::Format;
use crate::page_preview;
use crate::project_desk::ExportJob;

/// The width of the choices beside the preview.
const CHOICES_WIDTH: f32 = 296.0;
/// The share of the window's height that the preview takes.
const PREVIEW_HEIGHT: f32 = 0.65;

/// What the dialog shows and with what.
#[derive(Clone, Copy)]
pub(crate) struct ExportContext<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) lengths: LengthUnit,
    pub(crate) project: &'a Arc<Project>,
    pub(crate) exporters: &'a Exporters,
    pub(crate) today: Option<Date>,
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
    /// The title that the user gave a Project without one.
    pub(crate) title: Option<String>,
}

/// What the user has chosen so far.
#[derive(Debug)]
pub(crate) struct ExportDialog {
    content: ExportedContent,
    /// The place among the formats of the content.
    format: usize,
    page: PageFormat,
    /// The chosen scale; the largest that fits takes its place where it does not.
    scale: Option<Scale>,
    colours: PlanColours,
    title: Option<String>,
    shown_page: usize,
    /// The document as it is now; kept, since every frame shows it.
    printed: Option<Printed>,
}

impl ExportDialog {
    pub(crate) fn new(exporters: &Exporters) -> Self {
        let first = exporters.contents().first().copied();
        Self {
            content: first.unwrap_or(ExportedContent::TrackPlan),
            format: 0,
            page: PageFormat::default(),
            scale: None,
            colours: PlanColours::default(),
            title: None,
            shown_page: 0,
            printed: None,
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
            .show(ui, context.kit, |ui| self.columns(ui, context));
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

    /// Choices and preview, side by side where the dialog is wide enough.
    fn columns(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let gap = context.kit.length(LengthToken::Space6);
        let width = ui.available_width();
        let beside = width - CHOICES_WIDTH - gap;
        if beside < MIN_DIALOG_WIDTH.get() {
            self.choices(ui, context);
            self.preview(ui, context, width);
            return;
        }
        ui.spacing_mut().item_spacing.x = gap;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(CHOICES_WIDTH);
                self.choices(ui, context);
            });
            ui.vertical(|ui| {
                ui.set_width(beside);
                self.preview(ui, context, beside);
            });
        });
    }

    fn choices(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let translator = context.translator;
        let text = |id| translator.text(id).into_owned();
        self.title_field(ui, context);
        let contents = context.exporters.contents();
        let contents = contents
            .into_iter()
            .map(|one| (text(content_name(one)), one));
        let label = MessageId::new("export-what");
        if let Some(content) = Choice::new(label).show(ui, context.look(), contents, self.content) {
            self.content = content;
            self.format = 0;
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

    fn paper(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let text = |id| context.translator.text(id).into_owned();
        let papers = Paper::ALL.map(|paper| (paper.name().to_owned(), paper));
        let label = MessageId::new("export-paper");
        if let Some(paper) = Choice::new(label).show(ui, context.look(), papers, self.page.paper) {
            self.page.paper = paper;
        }
        let orientations = [
            (MessageId::new("export-portrait"), Orientation::Portrait),
            (MessageId::new("export-landscape"), Orientation::Landscape),
        ];
        let orientations = orientations.map(|(name, orientation)| (text(name), orientation));
        let label = MessageId::new("export-orientation");
        if let Some(chosen) =
            Choice::new(label).show(ui, context.look(), orientations, self.page.orientation)
        {
            self.page.orientation = chosen;
        }
    }

    /// The scale, of which only those are offered that fit, and the colours of the plan.
    fn plan(&mut self, ui: &mut Ui, context: ExportContext<'_>) {
        let translator = context.translator;
        let printed = self.printed(context);
        let chosen = printed.and_then(|printed| {
            let scales = printed.scales.iter();
            let scales = scales.map(|scale| (printed::scale_name(*scale, context), *scale));
            let label = MessageId::new("export-scale");
            Choice::new(label).show(ui, context.look(), scales, printed.document.scale?)
        });
        self.scale = chosen.or(self.scale);
        let label = translator.text(MessageId::new("export-layer-colours"));
        let hint = translator.text(MessageId::new("export-layer-colours-hint"));
        let marked = match self.colours {
            PlanColours::Layers => Marked::Yes,
            PlanColours::Black => Marked::No,
        };
        let field = CheckBox::new("colours", &label).hint(&hint);
        if let Some(marked) = field.show(ui, context.kit, marked) {
            self.colours = match marked {
                Marked::Yes => PlanColours::Layers,
                Marked::No => PlanColours::Black,
            };
        }
    }

    fn preview(&mut self, ui: &mut Ui, context: ExportContext<'_>, width: f32) {
        let ExportContext {
            kit, translator, ..
        } = context;
        let size = Vec2::new(width, ui.content_rect().height() * PREVIEW_HEIGHT);
        let is_document = matches!(self.format(context.exporters), Some(Format::Document(_)));
        let shown_page = self.shown_page;
        let layout = self.printed(context).and_then(|one| one.layout.as_ref());
        let layout = layout.filter(|_| is_document);
        let Some((layout, page)) = layout.and_then(|one| Some((one, one.pages.get(shown_page)?)))
        else {
            let (text, kind) = if is_document {
                (MessageId::new("export-no-fit"), ParagraphKind::Error)
            } else {
                (MessageId::new("export-no-preview"), ParagraphKind::Hint)
            };
            Paragraph::new("no-preview", &translator.text(text))
                .kind(kind)
                .show(ui, kit);
            return;
        };
        let count = layout.pages.len();
        let numbered = |id, place: usize| {
            let arguments = Arguments::new()
                .number("page", Number::whole(place + 1))
                .number("pages", Number::whole(count));
            translator.text_with(id, &arguments)
        };
        let name = numbered(MessageId::new("export-preview"), shown_page);
        page_preview::show(ui, kit, &name, (layout, page), size);
        if count > 1 {
            let pages =
                (0..count).map(|place| (numbered(MessageId::new("export-page"), place), place));
            let pages: Vec<_> = pages.collect();
            let label = MessageId::new("export-shown-page");
            if let Some(page) = Choice::new(label).show(ui, context.look(), pages, shown_page) {
                self.shown_page = page;
            }
        }
    }

    fn format(&self, exporters: &Exporters) -> Option<Format> {
        exporters.formats(self.content).get(self.format).copied()
    }

    /// The document that is printed now.
    fn printed(&mut self, context: ExportContext<'_>) -> Option<&Printed> {
        let Some(Format::Document(exporter)) = self.format(context.exporters) else {
            return None;
        };
        let notes = match exporter.pages {
            PageCount::Any => PlanNotes::Listed,
            PageCount::One => PlanNotes::LeftOut,
        };
        let job = PrintJob {
            project: Arc::clone(context.project),
            content: self.content,
            page: self.page,
            scale: self.scale,
            style: PlanStyle {
                colours: self.colours,
                notes,
            },
            title: self.title.clone(),
        };
        let kept = self.printed.take().filter(|kept| kept.job == job);
        let printed = kept.unwrap_or_else(|| Printed::new(job, context));
        let pages = printed.layout.as_ref().map_or(0, |one| one.pages.len());
        self.shown_page = self.shown_page.min(pages.saturating_sub(1));
        Some(self.printed.insert(printed))
    }

    /// What is exported, unless something is missing that the format demands.
    fn export(&mut self, context: ExportContext<'_>) -> Option<Export> {
        let format = self.format(context.exporters)?;
        let job = match format {
            Format::Project(exporter) => ExportJob::Project {
                exporter: exporter.component.id,
                language: context.translator.tag().to_owned(),
            },
            Format::Document(exporter) => {
                let printed = self.printed(context)?;
                printed.layout.as_ref()?;
                let lacks_title = printed.document.check().contains(&ExportFinding::NoTitle);
                if exporter.findings == FindingPolicy::Refuse && lacks_title {
                    return None;
                }

                ExportJob::Document {
                    exporter: exporter.component.id,
                    document: Arc::clone(&printed.document),
                }
            }
        };
        let title = self.title.clone();
        let title = title.filter(|title| !title.trim().is_empty());
        Some(Export { format, job, title })
    }
}

const fn content_name(content: ExportedContent) -> MessageId {
    match content {
        ExportedContent::TrackPlan => MessageId::new("export-track-plan"),
        ExportedContent::PartsList => MessageId::new("export-parts-list"),
    }
}
