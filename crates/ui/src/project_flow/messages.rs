// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user learns about work in the background.

use std::mem;
use std::sync::Arc;

use spwk_catalogue::api::ImportedSet;
use spwk_l10n::api::Translator;
use spwk_project::api::CommandError;

use crate::catalogue_text;
use crate::collection_text;
use crate::import_dialog::ImportDialog;
use crate::layout_dialog::LayoutDialog;
use crate::list_desk::ListPurpose;
use crate::project_desk::KeptVersion;
use crate::project_desk::ProjectMessage;
use crate::project_flow::ProjectFlow;
use crate::project_flow::step::Notice;
use crate::project_flow::step::Step;
use crate::project_text;
use crate::refusal_text;
use crate::vehicle_import_text;
use crate::version_dialog::VersionSubject;

/// Work that went well in the background.
#[derive(Debug)]
pub(super) enum Done {
    /// The export into the file with this name.
    Export(String),
    Import(Arc<ImportedSet>),
    /// So many vehicles are in the Collection now.
    Vehicles(usize),
    /// This version, or an empty Collection, took the place of the damaged file.
    Recovery(Option<KeptVersion>),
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
            Done::Vehicles(count) => vehicle_import_text::added(count, translator),
            Done::Recovery(version) => collection_text::recovered(version.as_ref(), translator),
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
                    let access = self.desk.state().collection.access;
                    self.step = Step::PreviewingLayout(LayoutDialog::new(preview, access));
                }
                ProjectMessage::Vehicles(preview) => self.step = self.choose_vehicles(preview),
                ProjectMessage::List(preview) => match preview.request.purpose {
                    ListPurpose::Prices => self.receive_prices(preview),
                    ListPurpose::Parts => self.receive_parts(preview),
                },
                ProjectMessage::CollectionRecovered(version) => {
                    self.done.push(Done::Recovery(version));
                }
                ProjectMessage::Notice(notice) => return Some(Notice::Project(notice)),
            }
        }
        let state = self.desk.state();
        let (project, collection) = (&state.left_unsaved, &state.collection.left_unsaved);
        let left = [
            (VersionSubject::Projects, project),
            (VersionSubject::Collection, collection),
        ];
        let mut left = left.into_iter();
        let (subject, version) = left.find_map(|(subject, version)| {
            let version = version.clone()?;
            (!self.offered.contains(&subject)).then_some((subject, version))
        })?;
        self.offered.push(subject);
        Some(Notice::LeftUnsaved(subject, version))
    }
}
