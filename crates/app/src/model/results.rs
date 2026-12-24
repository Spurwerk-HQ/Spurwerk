// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the open Project takes over from the file thread.

use std::mem;
use std::sync::Arc;

use spwk_catalogue::api::ThirdPartySource;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Opened;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_ui::api::ImportPreview;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::KnownImport;
use spwk_ui::api::MissingCollection;
use spwk_ui::api::ProjectAccess;
use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectNotice as Notice;
use spwk_ui::api::UnreadSets;

use super::Model;
use super::Reaction;
use super::problems::attach_failure;
use super::problems::import_failure;
use super::problems::missing_part;
use super::problems::open_failure;
use super::problems::save_problem;
use crate::catalogue_keeper::CatalogueChange;
use crate::project_files::FileResult;
use crate::project_files::NotePlace;

impl Model {
    /// Takes over what the file thread did; returns what the user has to know.
    pub(crate) fn file_done(
        &mut self,
        result: FileResult,
        versions: Arc<[KeptVersion]>,
    ) -> Reaction {
        self.versions = versions;
        let is_awaited = !matches!(result, FileResult::Kept(..));
        self.jobs = self.jobs.saturating_sub(is_awaited.into());
        let message = match result {
            FileResult::Started(catalogue, unread) => {
                let mut versions = self.versions.iter();
                self.left_unsaved = versions.find(|version| version.is_unsaved).cloned();
                self.catalogue = catalogue;
                (unread != UnreadSets::default()).then(|| Notice::CatalogueUnread(unread).into())
            }
            FileResult::Previewed(_, Ok(read)) => Some(self.preview(read)),
            FileResult::Previewed(file, Err(problem)) => {
                Some(Notice::NotImported(file.name(), import_failure(&problem)).into())
            }
            FileResult::Changed(change, Ok(catalogue)) => {
                self.catalogue = catalogue;
                self.editor.resolve(&self.catalogue);
                self.snapshot.is_outdated = true;
                match change {
                    CatalogueChange::Import(set) => Some(ProjectMessage::Imported(set)),
                    CatalogueChange::Remove(_) => None,
                }
            }
            FileResult::Changed(_, Err(problem)) => {
                Some(Notice::CatalogueNotSaved(save_problem(&problem)).into())
            }
            FileResult::Noted => None,
            FileResult::Image(hash, image) => {
                Some(ProjectMessage::Image(hash, image.map(Arc::new)))
            }
            FileResult::Attached(place, ..) if place.opening != self.opening => None,
            FileResult::Attached(NotePlace { note, .. }, _, Ok(attachment)) => {
                let attached = self.editor.execute(Command::Attach { note, attachment });
                Some(match attached {
                    Ok(_) => ProjectMessage::Attached(note),
                    Err(reason) => ProjectMessage::Refused(reason),
                })
            }
            FileResult::Attached(_, file, Err(problem)) => {
                Some(Notice::NotAttached(file.name(), attach_failure(&problem)).into())
            }
            FileResult::Exported(file, Ok(())) => Some(ProjectMessage::Exported(file.name())),
            FileResult::Exported(file, Err(problem)) => {
                Some(Notice::NotExported(file.name(), save_problem(&problem)).into())
            }
            FileResult::Kept(_, Ok(())) => {
                self.has_told_failure = false;
                None
            }
            FileResult::Kept(state, Err(problem)) => {
                // The next attempt may succeed with the same state.
                self.kept = self.kept.filter(|kept| *kept != state);
                let is_told = mem::replace(&mut self.has_told_failure, true);
                (!is_told).then(|| Notice::NotKept(save_problem(&problem)).into())
            }
            FileResult::ReadVersion(version, Ok(opened)) => {
                return self.open_version(version, opened);
            }
            FileResult::ReadVersion(version, Err(problem)) => Some(
                Notice::NotOpened(version.name.unwrap_or_default(), open_failure(problem)).into(),
            ),
            FileResult::Read(file, Ok(opened)) => return self.open(file, opened),
            FileResult::Read(file, Err(problem)) => {
                Some(Notice::NotOpened(file.name(), open_failure(problem)).into())
            }
            FileResult::Written(file, state, Ok(())) => {
                self.file = Some(file);
                self.access = ProjectAccess::Editable;
                self.editor.mark_saved(state);
                self.kept = None;
                None
            }
            FileResult::Written(file, _, Err(problem)) => {
                Some(Notice::NotSaved(file.name(), save_problem(&problem)).into())
            }
        };
        Reaction {
            job: None,
            messages: message.into_iter().collect(),
        }
    }

    fn open(&mut self, file: FileLocation, opened: Opened<Project>) -> Reaction {
        let project = opened.scope.resolved(&self.catalogue);
        self.replace(Editor::new(project), Some(file));
        self.tell_limits(opened.access)
    }

    fn open_version(&mut self, version: KeptVersion, opened: Opened<Project>) -> Reaction {
        let project = opened.scope.resolved(&self.catalogue);
        self.replace(Editor::recovered(project), None);
        self.name = version.name;
        self.kept = version.is_unsaved.then(|| self.editor.state());
        self.tell_limits(opened.access)
    }

    /// Limits what the user can do with the Project just opened, and tells what is missing.
    fn tell_limits(&mut self, access: Access) -> Reaction {
        let mut messages = Vec::new();
        if let Access::ReadOnly(parts) = access {
            let parts = parts.into_iter().filter_map(missing_part);
            self.access = ProjectAccess::ReadOnly(parts.collect());
            messages.push(Notice::OpenedReadOnly.into());
        }
        let missing = self.editor.project().missing_sources().into_iter();
        let missing: Vec<_> = missing
            .map(|source| MissingCollection {
                source: source.clone(),
                known: self.known(source),
            })
            .collect();
        if !missing.is_empty() {
            messages.push(Notice::MissingArticles(missing).into());
        }
        Reaction {
            job: None,
            messages,
        }
    }

    fn preview(&self, read: ImportedArticles) -> ProjectMessage {
        ProjectMessage::Preview(Arc::new(ImportPreview {
            known: self.known(read.set.source()),
            set: Arc::new(read.set),
            skipped: read.skipped,
            other_entries: read.other_entries,
        }))
    }

    /// What the Catalogue has of the collection of `source`.
    fn known(&self, source: &ThirdPartySource) -> KnownImport {
        let mut imports = self
            .catalogue
            .imports()
            .iter()
            .map(|import| import.source());
        if imports.clone().any(|known| known == source) {
            KnownImport::SameVersion
        } else if imports.any(|known| known.is_version_of(source)) {
            KnownImport::OtherVersion
        } else {
            KnownImport::None
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_attachment::api::Attachment;
    use spwk_shared_kernel::api::ObjectId;
    use spwk_track::api::DrawingShape;
    use spwk_track::api::Note;
    use spwk_ui::api::ProjectRequest;

    use super::*;

    #[test]
    fn a_file_that_comes_late_goes_into_no_other_project() {
        let mut model = Model::default();
        let place = NotePlace {
            opening: model.opening,
            note: ObjectId::new(2).unwrap(),
        };
        let shape = DrawingShape::Note(Note {
            at: DVec2::ZERO,
            text: String::new(),
            link: None,
            files: Vec::new(),
        });
        let layer = ObjectId::FIRST;
        for expected in [true, false] {
            let shape = shape.clone();
            model.request(ProjectRequest::Edit(Command::Annotate { shape, layer }));
            assert_eq!(model.editor.project().last_id(), place.note);
            let file = FileLocation::new("plan.txt".into());
            let read = Ok(Attachment::new(b"plan", "txt").unwrap());
            let result = FileResult::Attached(place, file, read);
            let told = model.file_done(result, Arc::default()).messages;
            assert_eq!(told == [ProjectMessage::Attached(place.note)], expected);
            model.request(ProjectRequest::New);
        }
    }
}
