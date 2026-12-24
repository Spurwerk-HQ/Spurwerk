// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The platform's dialogs for files.

use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileKind;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use spwk_shared_kernel::api::MessageId;

use crate::project_desk::ProjectRequest;
use crate::project_flow::Goal;
use crate::project_flow::Notice;
use crate::project_flow::ProjectFlow;
use crate::project_flow::Step;
use crate::project_text;

/// The extension of a Project's file.
const EXTENSION: &str = "spwk";

impl ProjectFlow {
    pub(super) fn choose(&mut self, goal: Goal, translator: &Translator) -> Step {
        let state = self.desk.state();
        let project_kind = (MessageId::new("project-file-kind"), EXTENSION);
        let (title, (kind, extension)) = match &goal {
            Goal::Open => (MessageId::new("project-open-title"), project_kind),
            Goal::Save(_) => (MessageId::new("project-save-title"), project_kind),
            Goal::Export(export) => {
                let file = export.format.file();
                (MessageId::new("export-title"), (file.name, file.extension))
            }
            Goal::Import(importer) => {
                let file = importer.file;
                (MessageId::new("import-title"), (file.name, file.extension))
            }
        };
        let purpose = match goal {
            Goal::Open | Goal::Import(_) => FilePurpose::Open,
            Goal::Save(_) | Goal::Export(_) => FilePurpose::Save {
                suggested_name: project_text::name(state, translator),
            },
        };
        self.chooser.ask(FileQuestion {
            purpose,
            title: translator.text(title).into_owned(),
            kind: FileKind {
                name: translator.text(kind).into_owned(),
                extension,
            },
        });
        Step::Choosing(goal)
    }

    pub(super) fn follow_chooser(&mut self, goal: Goal) -> Step {
        let file = match self.chooser.answer() {
            FileAnswer::Waiting => return Step::Choosing(goal),
            FileAnswer::Cancelled => return Step::Idle,
            FileAnswer::Failed => {
                self.notice = Some(Notice::NoChooser);
                return Step::Idle;
            }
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
        }
    }
}
