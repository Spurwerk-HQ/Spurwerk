// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the open Projects take over from the file thread.

use std::mem;
use std::sync::Arc;

use spwk_catalogue::api::CatalogueCommand;
use spwk_catalogue::api::ThirdPartySource;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Opened;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_ui::api::ImportPreview;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::KnownImport;
use spwk_ui::api::LayoutPreview;
use spwk_ui::api::ListPreview;
use spwk_ui::api::MissingCollection;
use spwk_ui::api::ProjectAccess;
use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectNotice as Notice;
use spwk_ui::api::UnreadPrices;
use spwk_ui::api::UnreadSets;
use spwk_ui::api::VehiclePreview;

use super::Model;
use super::Reaction;
use super::open_collection::told;
use super::open_project::OpenProject;
use super::open_project::file_stem;
use super::problems::attach_failure;
use super::problems::import_failure;
use super::problems::missing_part;
use super::problems::open_failure;
use super::problems::save_problem;
use crate::catalogue_keeper::CatalogueChange;
use crate::catalogue_keeper::ChangedCatalogue;
use crate::catalogue_keeper::ReadLayout;
use crate::collection_keeper::CollectionResult;
use crate::file_problem::FileProblem;
use crate::price_keeper::ChangedPrices;
use crate::project_files::FileResult;
use crate::project_files::NotePlace;
use crate::project_files::Start;
use crate::version_keeper::KeptVersions;

impl Model {
    /// Takes over what the file thread did; returns what the user has to know.
    pub(crate) fn file_done(&mut self, result: FileResult, versions: KeptVersions) -> Reaction {
        self.versions = versions.projects;
        self.collection.set_versions(versions.collection);
        let is_awaited = !matches!(
            result,
            FileResult::Kept(..) | FileResult::Collection(CollectionResult::Kept(..))
        );
        self.jobs = self.jobs.saturating_sub(is_awaited.into());
        let message = match result {
            FileResult::Started(start) => return self.started(start),
            FileResult::Previewed(_, Ok(read)) => Some(self.preview(read)),
            FileResult::Previewed(file, Err(problem)) => {
                Some(Notice::NotImported(file.name(), import_failure(&problem)).into())
            }
            FileResult::LayoutRead(file, Ok(layout)) => {
                Some(layout_preview(file_stem(&file), *layout))
            }
            FileResult::LayoutRead(file, Err(problem)) => {
                Some(Notice::LayoutNotImported(file.name(), import_failure(&problem)).into())
            }
            FileResult::VehiclesRead(file, Ok(read)) => {
                let name = file_stem(&file);
                let preview = Arc::new(VehiclePreview { name, read });
                Some(ProjectMessage::Vehicles(preview))
            }
            FileResult::VehiclesRead(file, Err(problem)) => {
                Some(Notice::VehiclesNotImported(file.name(), import_failure(&problem)).into())
            }
            FileResult::Changed(change, Ok(changed)) => self.catalogue_changed(change, changed),
            FileResult::Changed(_, Err(problem)) => {
                Some(Notice::CatalogueNotSaved(save_problem(&problem)).into())
            }
            FileResult::ListRead(request, Ok(list)) => {
                Some(ProjectMessage::List(Arc::new(ListPreview {
                    request,
                    list,
                })))
            }
            FileResult::ListRead(request, Err(problem)) => {
                let name = request.file.name();
                Some(
                    Notice::ListNotImported(request.purpose, name, import_failure(&problem)).into(),
                )
            }
            FileResult::PricesChanged(Ok(ChangedPrices { prices, history })) => {
                (self.prices, self.price_history) = (prices, history);
                None
            }
            FileResult::PricesChanged(Err(problem)) => {
                Some(Notice::PricesNotSaved(save_problem(&problem)).into())
            }
            FileResult::Collection(result) => self.collection_done(result),
            FileResult::Noted => None,
            FileResult::Image(hash, image) => {
                Some(ProjectMessage::Image(hash, image.map(Arc::new)))
            }
            FileResult::Attached(NotePlace { opening, note }, _, Ok(attachment)) => {
                self.opened(opening).map(|project| {
                    let attach = Command::Attach { note, attachment };
                    match project.editor.execute(attach) {
                        Ok(_) => ProjectMessage::Attached(note),
                        Err(reason) => ProjectMessage::Refused(reason),
                    }
                })
            }
            FileResult::Attached(_, file, Err(problem)) => {
                Some(Notice::NotAttached(file.name(), attach_failure(&problem)).into())
            }
            FileResult::Exported(file, Ok(())) => Some(ProjectMessage::Exported(file.name())),
            FileResult::Exported(file, Err(problem)) => {
                Some(Notice::NotExported(file.name(), save_problem(&problem)).into())
            }
            FileResult::Kept(opening, state, result) => self.kept(opening, state, result),
            FileResult::ReadVersion(opening, version, Ok(opened)) => {
                return self.open_version(opening, version, opened);
            }
            FileResult::ReadVersion(_, version, Err(problem)) => Some(
                Notice::NotOpened(version.name.unwrap_or_default(), open_failure(problem)).into(),
            ),
            FileResult::IsOpen(opening) => {
                self.show(opening);
                None
            }
            FileResult::Read(opening, file, Ok(opened)) => {
                return self.open(opening, file, opened);
            }
            FileResult::Read(_, file, Err(problem)) => {
                Some(Notice::NotOpened(file.name(), open_failure(problem)).into())
            }
            FileResult::Written(opening, file, state, Ok(())) => {
                self.saved(opening, file, state);
                None
            }
            FileResult::Written(_, file, _, Err(problem)) => {
                Some(Notice::NotSaved(file.name(), save_problem(&problem)).into())
            }
        };
        Reaction {
            jobs: Vec::new(),
            messages: message.into_iter().collect(),
        }
    }

    /// Notes that `file` holds a state of the Project with the number `opening`.
    fn saved(&mut self, opening: u64, file: FileLocation, state: u64) {
        if let Some(project) = self.opened(opening) {
            project.file = Some(file);
            project.access = ProjectAccess::Editable;
            project.editor.mark_saved(state);
            project.kept = None;
        }
    }

    /// Notes whether a state of the Project with the number `opening` is kept as a version.
    fn kept(
        &mut self,
        opening: u64,
        state: u64,
        result: Result<(), FileProblem>,
    ) -> Option<ProjectMessage> {
        if let (Err(_), Some(project)) = (&result, self.opened(opening)) {
            // The next attempt may succeed with the same state.
            project.kept = project.kept.filter(|kept| *kept != state);
        }
        let Err(problem) = result else {
            self.has_told_failure = false;
            return None;
        };
        let is_told = mem::replace(&mut self.has_told_failure, true);
        (!is_told).then(|| Notice::NotKept(save_problem(&problem)).into())
    }

    /// Takes over what became of the Collection or its versions.
    fn collection_done(&mut self, result: CollectionResult) -> Option<ProjectMessage> {
        let notice = match result {
            CollectionResult::Saved(state, result) => self.collection.saved(state, result),
            CollectionResult::Kept(state, result) => self.collection.kept(state, result),
            CollectionResult::VersionRead(version, read) => self.collection.restore(&version, read),
            CollectionResult::Noted => None,
            CollectionResult::Recovered(result) => return Some(self.collection.recovered(result)),
        };
        notice.map(told)
    }

    /// Takes over what the file thread found when it began.
    fn started(&mut self, start: Start) -> Reaction {
        let mut versions = self.versions.iter();
        self.left_unsaved = versions.find(|version| version.is_unsaved).cloned();
        self.catalogue = start.catalogue;
        let is_unread = start.unread != UnreadSets::default();
        let unread = is_unread.then_some(Notice::CatalogueUnread(start.unread));
        let no_prices = match start.prices {
            Ok(prices) => {
                self.prices = prices;
                None
            }
            Err(UnreadPrices) => Some(Notice::PricesUnread),
        };
        let collection = self.collection.found(start.collection).map(told);
        let notices = unread.into_iter().chain(no_prices);
        let messages = notices.map(ProjectMessage::from).chain(collection);
        Reaction {
            jobs: Vec::new(),
            messages: messages.collect(),
        }
    }

    fn catalogue_changed(
        &mut self,
        change: CatalogueChange,
        ChangedCatalogue { catalogue, history }: ChangedCatalogue,
    ) -> Option<ProjectMessage> {
        for project in self.projects() {
            project.editor.resolve(&catalogue);
            project.snapshot.state = None;
        }
        self.catalogue = catalogue;
        self.catalogue_history = history;
        match change {
            CatalogueChange::Execute(CatalogueCommand::Import(set)) => {
                Some(ProjectMessage::Imported(set))
            }
            CatalogueChange::Execute(CatalogueCommand::RemoveImport(_))
            | CatalogueChange::Undo
            | CatalogueChange::Redo => None,
        }
    }

    fn open(&mut self, opening: u64, file: FileLocation, opened: Opened<Project>) -> Reaction {
        let project = opened.scope.resolved(&self.catalogue);
        self.add(OpenProject::new(opening, Editor::new(project), Some(file)));
        self.tell_limits(opened.access)
    }

    fn open_version(
        &mut self,
        opening: u64,
        version: KeptVersion,
        opened: Opened<Project>,
    ) -> Reaction {
        let project = opened.scope.resolved(&self.catalogue);
        let mut project = OpenProject::new(opening, Editor::recovered(project), None);
        project.name = version.name;
        project.kept = version.is_unsaved.then(|| project.editor.state());
        self.add(project);
        self.tell_limits(opened.access)
    }

    /// Opens an imported layout as a Project that no file holds yet.
    pub(super) fn open_layout(&mut self, layout: &LayoutPreview, suggestions: Suggestions) {
        // The Catalogue may have changed since the layout was read.
        let project = layout
            .chosen(suggestions)
            .project()
            .clone()
            .resolved(&self.catalogue);
        let opening = self.next_opening();
        let mut project = OpenProject::new(opening, Editor::recovered(project), None);
        project.name = Some(layout.name.clone());
        self.add(project);
    }

    /// Limits what the user can do with the Project just opened, and tells what is missing.
    fn tell_limits(&mut self, access: Access) -> Reaction {
        let mut messages = Vec::new();
        if let Access::ReadOnly(parts) = access {
            let parts = parts.into_iter().filter_map(missing_part);
            self.shown.access = ProjectAccess::ReadOnly(parts.collect());
            messages.push(Notice::OpenedReadOnly.into());
        }
        let missing = self.shown.editor.project().missing_sources().into_iter();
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
            jobs: Vec::new(),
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

/// What the window learns about the layout in the file `name`.
fn layout_preview(name: String, layout: ReadLayout) -> ProjectMessage {
    let ReadLayout {
        import,
        confirmed,
        vehicles,
    } = layout;
    let vehicles = (!vehicles.is_empty()).then(|| {
        let read = ImportedVehicles {
            vehicles,
            ..ImportedVehicles::default()
        };
        let name = name.clone();
        Arc::new(VehiclePreview { name, read })
    });
    ProjectMessage::Layout(Arc::new(LayoutPreview {
        name,
        import,
        confirmed,
        vehicles,
    }))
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
            opening: model.shown.opening,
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
            assert_eq!(model.shown.editor.project().last_id(), place.note);
            let file = FileLocation::new("plan.txt".into());
            let read = Ok(Attachment::new(b"plan", "txt").unwrap());
            let result = FileResult::Attached(place, file, read);
            let told = model.file_done(result, KeptVersions::default()).messages;
            assert_eq!(told == [ProjectMessage::Attached(place.note)], expected);
            model.request(ProjectRequest::Close);
        }
    }
}
