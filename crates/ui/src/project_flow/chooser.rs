// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which file the user is asked for, and what happens with it.

use eframe::egui::Ui;
use spwk_attachment::api::MediaType;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileKind;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;

use crate::attachment_dialog::AttachmentDialog;
use crate::project_desk::ExportJob;
use crate::project_desk::ProjectRequest;
use crate::project_flow::Goal;
use crate::project_flow::ProjectFlow;
use crate::project_flow::Step;
use crate::project_text;

/// The extension of a Project's file.
const EXTENSION: &str = "spwk";

/// A question that every file answers.
const ANY_FILE: (MessageId, Option<&str>) = (MessageId::new("any-file-kind"), None);

impl Goal {
    /// Where the user goes on without a file.
    fn given_up(self) -> Step {
        match self {
            Self::Open | Self::Save(_) | Self::Export(_) | Self::Import(_) => Step::Idle,
            Self::Attach(note) => Step::ShowingAttachments(AttachmentDialog::new(note)),
            Self::ExportAttachment(copy) => Step::ShowingAttachments(copy.list),
        }
    }
}

impl ProjectFlow {
    pub(super) fn choose(&mut self, goal: Goal, translator: &Translator) -> Step {
        let state = self.desk.state();
        let project_kind = (MessageId::new("project-file-kind"), Some(EXTENSION));
        let (title, (kind, extension)) = match &goal {
            Goal::Open => (MessageId::new("project-open-title"), project_kind),
            Goal::Save(_) => (MessageId::new("project-save-title"), project_kind),
            Goal::Export(export) => {
                let file = export.format.file();
                (
                    MessageId::new("export-title"),
                    (file.name, Some(file.extension)),
                )
            }
            Goal::Import(importer) => {
                let file = importer.file;
                (
                    MessageId::new("import-title"),
                    (file.name, Some(file.extension)),
                )
            }
            Goal::Attach(_) => (MessageId::new("attach-title"), ANY_FILE),
            Goal::ExportAttachment(copy) => {
                let kind = copy.attachment.media_type();
                let (name, _) = ANY_FILE;
                let extension = (kind != MediaType::Other).then(|| kind.extension());
                (MessageId::new("attachment-export-title"), (name, extension))
            }
        };
        let purpose = match &goal {
            Goal::Open | Goal::Import(_) | Goal::Attach(_) => FilePurpose::Open,
            Goal::ExportAttachment(copy) => FilePurpose::Save {
                suggested_name: copy.title.clone(),
            },
            Goal::Save(_) | Goal::Export(_) => FilePurpose::Save {
                suggested_name: project_text::name(state, translator),
            },
        };
        let question = FileQuestion {
            purpose,
            title: translator.text(title).into_owned(),
            kind: FileKind {
                name: translator.text(kind).into_owned(),
                extension,
            },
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
            Goal::Import(importer) => {
                let importer = importer.component.id;
                self.desk.ask(ProjectRequest::PreviewImport(importer, file));
                Step::Opening
            }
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
}
