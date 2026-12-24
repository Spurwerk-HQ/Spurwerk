// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user learns about work in the background.

use std::mem;
use std::sync::Arc;

use spwk_catalogue::api::ImportedSet;
use spwk_l10n::api::Translator;
use spwk_project::api::CommandError;

use crate::catalogue_text;
use crate::import_dialog::ImportDialog;
use crate::layout_dialog::LayoutDialog;
use crate::list_desk::ListPurpose;
use crate::project_desk::ProjectMessage;
use crate::project_flow::Notice;
use crate::project_flow::ProjectFlow;
use crate::project_flow::Step;
use crate::project_text;
use crate::refusal_text;

/// Work that went well in the background.
#[derive(Debug)]
pub(super) enum Done {
    /// The export into the file with this name.
    Export(String),
    Import(Arc<ImportedSet>),
    /// An edit that the Project did not take.
    Refused(CommandError),
}

impl ProjectFlow {
    /// Says what is done in the background since the last call.
    pub(crate) fn take_done(&mut self, translator: &Translator) -> Vec<String> {
        let done = mem::take(&mut self.done).into_iter();
        done.map(|done| match done {
            Done::Export(file) => project_text::exported(&file, translator),
            Done::Import(set) => catalogue_text::imported(&set, translator),
            Done::Refused(reason) => refusal_text::refused(reason, translator),
        })
        .collect()
    }

    /// Takes over what the desk tells; returns what the user has to read next.
    pub(super) fn next_notice(&mut self) -> Option<Notice> {
        while let Some(message) = self.desk.take_message() {
            match message {
                ProjectMessage::Exported(file) => self.done.push(Done::Export(file)),
                ProjectMessage::Imported(set) => self.done.push(Done::Import(set)),
                ProjectMessage::Attached(note) => self.describe_last(note),
                ProjectMessage::Refused(reason) => self.done.push(Done::Refused(reason)),
                ProjectMessage::Image(hash, image) => {
                    if let Step::Exporting(dialog) = &mut self.step {
                        dialog.receive_image(hash, image);
                    }
                }
                ProjectMessage::Preview(preview) => {
                    self.step = Step::Importing(ImportDialog::new(preview));
                }
                ProjectMessage::Layout(preview) => {
                    self.step = Step::PreviewingLayout(LayoutDialog::new(preview));
                }
                ProjectMessage::List(preview) => match preview.request.purpose {
                    ListPurpose::Prices => self.receive_prices(preview),
                    ListPurpose::Parts => self.receive_parts(preview),
                },
                ProjectMessage::Notice(notice) => return Some(Notice::Project(notice)),
            }
        }
        if self.is_recovery_offered {
            return None;
        }
        let version = self.desk.state().left_unsaved.clone()?;
        self.is_recovery_offered = true;
        Some(Notice::LeftUnsaved(version))
    }
}
