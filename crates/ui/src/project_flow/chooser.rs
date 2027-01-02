// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which file the user is asked for, and what happens with it.

use eframe::egui::Ui;
use spwk_attachment::api::MediaType;
use spwk_l10n::api::Translator;
use spwk_ports_interchange::api::ListImporterDescriptor;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileKind;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;

use crate::attachment_dialog::AttachmentDialog;
use crate::list_desk::ListPurpose;
use crate::list_desk::ListRequest;
use crate::price_dialog::PriceDialog;
use crate::project_desk::ExportJob;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ProjectFlow;
use crate::project_flow::step::Goal;
use crate::project_flow::step::Step;
use crate::project_text;

/// The extension of a Project's file.
const EXTENSION: &str = "spwk";

/// What files are called where every one fits.
const ANY_FILE: MessageId = MessageId::new("any-file-kind");

impl Goal {
    /// Where the user goes on without a file.
    fn given_up(self) -> Step {
        match self {
            Self::Open
            | Self::Save(_)
            | Self::Export(_)
            | Self::Import
            | Self::ImportLayout
            | Self::ImportVehicles
            | Self::ImportParts(_) => Step::Idle,
            Self::ImportPrices(_) => Step::ListingPrices(PriceDialog::default()),
            Self::Attach(note) => Step::ShowingAttachments(AttachmentDialog::new(note)),
            Self::ExportAttachment(copy) => Step::ShowingAttachments(copy.list),
        }
    }
}

impl ProjectFlow {
    pub(super) fn choose(&mut self, goal: Goal, translator: &Translator) -> Step {
        let state = self.desk.state();
        let project_kind = (MessageId::new("project-file-kind"), vec![EXTENSION]);
        let (title, (kind, extensions)) = match &goal {
            Goal::Open => (MessageId::new("project-open-title"), project_kind),
            Goal::Save(_) => (MessageId::new("project-save-title"), project_kind),
            Goal::Export(export) => {
                let file = export.format.file();
                let kind = (file.name, vec![file.extension]);
                (MessageId::new("export-title"), kind)
            }
            Goal::Import => {
                let importers = self.components.importers.iter();
                let files = importers.flat_map(|importer| importer.files);
                let extensions = files.map(|file| file.extension).collect();
                let kind = (MessageId::new("article-file-kind"), extensions);
                (MessageId::new("import-title"), kind)
            }
            Goal::ImportLayout => {
                let files = self.components.layout_importers.iter();
                let files = files.flat_map(|importer| importer.files);
                let extensions = files.map(|file| file.extension).collect();
                let kind = (MessageId::new("layout-file-kind"), extensions);
                (MessageId::new("layout-title"), kind)
            }
            Goal::ImportVehicles => {
                let files = self.components.vehicle_importers.iter();
                let files = files.flat_map(|importer| importer.files);
                let extensions = files.map(|file| file.extension).collect();
                let kind = (MessageId::new("vehicle-import-file-kind"), extensions);
                (MessageId::new("vehicle-import-title"), kind)
            }
            Goal::ImportPrices(importer) => {
                let file = importer.file;
                let kind = (file.name, vec![file.extension]);
                (MessageId::new("price-list-title"), kind)
            }
            Goal::ImportParts(importer) => {
                let file = importer.file;
                let kind = (file.name, vec![file.extension]);
                (MessageId::new("parts-list-title"), kind)
            }
            Goal::Attach(_) => (MessageId::new("attach-title"), (ANY_FILE, Vec::new())),
            Goal::ExportAttachment(copy) => {
                let kind = copy.attachment.media_type();
                let extension = (kind != MediaType::Other).then(|| kind.extension());
                let kind = (ANY_FILE, extension.into_iter().collect());
                (MessageId::new("attachment-export-title"), kind)
            }
        };
        let kind = FileKind {
            name: translator.text(kind).into_owned(),
            extensions,
        };
        let purpose = match &goal {
            Goal::Open
            | Goal::Import
            | Goal::ImportLayout
            | Goal::ImportVehicles
            | Goal::ImportPrices(_)
            | Goal::ImportParts(_)
            | Goal::Attach(_) => FilePurpose::Open(kind),
            Goal::ExportAttachment(copy) => FilePurpose::Save {
                kind,
                suggested_name: copy.title.clone(),
            },
            Goal::Save(_) | Goal::Export(_) => FilePurpose::Save {
                kind,
                suggested_name: project_text::name(state, translator),
            },
        };
        let question = FileQuestion {
            purpose,
            title: translator.text(title).into_owned(),
        };
        self.files.ask(question, state.file.as_ref());
        Step::Choosing(goal)
    }

    pub(super) fn follow_choice(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        goal: Goal,
    ) -> Step {
        let file = match self.files.show(ui, kit, translator) {
            FileAnswer::Waiting => return Step::Choosing(goal),
            FileAnswer::Cancelled | FileAnswer::Failed => return goal.given_up(),
            FileAnswer::Chosen(file) => file,
        };
        match goal {
            Goal::Open => {
                self.desk.ask(ProjectRequest::Open(file));
                Step::Opening
            }
            Goal::Save(next) => {
                self.desk.ask(ProjectRequest::SaveAs(file));
                next.map_or(Step::Idle, Step::Saving)
            }
            Goal::Import => {
                self.desk.ask(ProjectRequest::PreviewImport(file));
                Step::Opening
            }
            Goal::ImportLayout => {
                self.desk.ask(ProjectRequest::ReadLayout(file));
                Step::Opening
            }
            Goal::ImportVehicles => {
                self.desk.ask(ProjectRequest::ReadVehicles(file));
                Step::Opening
            }
            Goal::ImportPrices(importer) => self.read_list(ListPurpose::Prices, importer, file),
            Goal::ImportParts(importer) => self.read_list(ListPurpose::Parts, importer, file),
            Goal::Export(export) => {
                self.desk.ask(ProjectRequest::Export(file, export.job));
                Step::Idle
            }
            Goal::Attach(note) => {
                self.desk.ask(ProjectRequest::Attach(note, file));
                Step::Attaching(note)
            }
            Goal::ExportAttachment(copy) => {
                let job = ExportJob::Attachment(Box::new(copy.attachment));
                self.desk.ask(ProjectRequest::Export(file, job));
                Step::ShowingAttachments(copy.list)
            }
        }
    }

    fn read_list(
        &mut self,
        purpose: ListPurpose,
        importer: ListImporterDescriptor,
        file: FileLocation,
    ) -> Step {
        self.desk.ask(ProjectRequest::ReadList(ListRequest {
            purpose,
            importer: importer.component.id,
            file,
            separator: None,
        }));
        Step::Opening
    }
}
