// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The open Projects with their files, as the model thread owns them (04 §5.1).

mod lost_files;
mod open_collection;
mod open_project;
mod problems;
mod results;

use std::mem;
use std::sync::Arc;
use std::time::Duration;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::CatalogueHistory;
use spwk_plan_check::api::Finding;
use spwk_ports_platform::api::FileLocation;
use spwk_prices::api::PriceHistory;
use spwk_prices::api::PriceList;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_ui::api::Autosave;
use spwk_ui::api::AutosaveSwitch;
use spwk_ui::api::ExportJob;
use spwk_ui::api::KeptVersion;
use spwk_ui::api::ProjectAccess;
use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectRequest;
use spwk_ui::api::ProjectState;
use spwk_ui::api::Work;

use self::lost_files::without_files;
use self::open_collection::OpenCollection;
use self::open_project::OpenProject;
use crate::catalogue_keeper::CatalogueChange;
use crate::file_job::FileJob;
use crate::file_job::FileResult;
use crate::file_job::NotePlace;
use crate::file_job::VersionNote;
use crate::price_keeper::PriceChange;
use crate::version_keeper::KeptVersions;

/// What the model thread is told.
#[derive(Debug)]
pub(crate) enum Message {
    /// The window asks for something.
    Request(ProjectRequest),
    /// A file is read or written, after which there are these earlier versions.
    File(Box<FileResult>, KeptVersions),
    /// This is what the checks find in a Project.
    Checked(Arc<Project>, Arc<[Finding]>),
    /// The file thread has ended and does nothing any more.
    FilesLost,
    /// The window is gone.
    End,
}

/// What follows from a message.
#[derive(Debug, Default)]
pub(crate) struct Reaction {
    /// What the file thread has to do.
    pub(crate) jobs: Vec<FileJob>,
    /// What the user has to know.
    pub(crate) messages: Vec<ProjectMessage>,
}

/// The open Projects, of which the window shows one.
#[derive(Debug)]
pub(crate) struct Model {
    shown: OpenProject,
    /// The others, in the order in which they were opened.
    others: Vec<OpenProject>,
    /// The number of the Project opened last.
    last_opening: u64,
    /// How many jobs the file thread still has that the user waits for.
    jobs: usize,
    /// Whether the file thread has ended by a fault.
    are_files_lost: bool,
    autosave: Autosave,
    /// Whether the user knows that no versions are kept.
    has_told_failure: bool,
    versions: Arc<[KeptVersion]>,
    left_unsaved: Option<KeptVersion>,
    catalogue: Arc<Catalogue>,
    catalogue_history: CatalogueHistory,
    prices: Arc<PriceList>,
    price_history: PriceHistory,
    collection: OpenCollection,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            shown: OpenProject::new(0, Editor::new(Project::default()), None),
            others: Vec::new(),
            last_opening: 0,
            // The file thread tells first which versions there are.
            jobs: 1,
            are_files_lost: false,
            autosave: Autosave::default(),
            has_told_failure: false,
            versions: Arc::default(),
            left_unsaved: None,
            catalogue: Arc::default(),
            catalogue_history: CatalogueHistory::default(),
            prices: Arc::default(),
            price_history: PriceHistory::default(),
            collection: OpenCollection::default(),
        }
    }
}

impl Model {
    /// Takes a new snapshot if the shown Project has changed; returns it for the checks.
    pub(crate) fn refresh(&mut self) -> Option<Arc<Project>> {
        self.shown.refresh()
    }

    /// Takes over what the checks found, unless the Project has changed since.
    pub(crate) fn checked(&mut self, project: &Arc<Project>, findings: Arc<[Finding]>) {
        let mut all = self.projects();
        if let Some(checked) = all.find(|one| Arc::ptr_eq(project, &one.snapshot.project)) {
            checked.findings = findings;
            checked.checks = Work::Done;
        }
    }

    /// The state as the window shows it.
    pub(crate) fn state(&self) -> ProjectState {
        let shown = &self.shown;
        let all = self.others.iter().chain([shown]);
        let mut open: Vec<_> = all.map(OpenProject::describe).collect();
        open.sort_unstable_by_key(|project| project.opening);
        ProjectState {
            project: Arc::clone(&shown.snapshot.project),
            opening: shown.opening,
            open: open.into(),
            file: shown.file.clone(),
            name: shown.name.clone(),
            access: shown.access.clone(),
            changes: shown.changes(),
            undo: shown.editor.next_undo(),
            redo: shown.editor.next_redo(),
            work: if self.jobs == 0 {
                Work::Done
            } else {
                Work::Busy
            },
            findings: Arc::clone(&shown.findings),
            checks: shown.checks,
            versions: Arc::clone(&self.versions),
            left_unsaved: self.left_unsaved.clone(),
            catalogue: Arc::clone(&self.catalogue),
            catalogue_history: self.catalogue_history,
            prices: Arc::clone(&self.prices),
            price_history: self.price_history,
            collection: self.collection.state(),
        }
    }

    fn projects(&mut self) -> impl Iterator<Item = &mut OpenProject> {
        self.others.iter_mut().chain([&mut self.shown])
    }

    /// The Project with this number, unless it was closed.
    fn opened(&mut self, opening: u64) -> Option<&mut OpenProject> {
        self.projects().find(|project| project.opening == opening)
    }

    /// The number of the next Project.
    const fn next_opening(&mut self) -> u64 {
        self.last_opening += 1;
        self.last_opening
    }

    /// Does what the window asks for.
    pub(crate) fn request(&mut self, request: ProjectRequest) -> Reaction {
        let mut reaction = if let ProjectRequest::Collection(request) = request {
            self.collection.request(request)
        } else {
            self.project_request(request)
        };
        let mut jobs = reaction.jobs.iter();
        if jobs.any(|job| matches!(job, FileJob::Write { .. })) {
            reaction.jobs.extend(self.collection.save());
        }
        if self.are_files_lost {
            return without_files(reaction);
        }
        self.jobs += reaction.jobs.len();
        reaction
    }

    fn project_request(&mut self, request: ProjectRequest) -> Reaction {
        let is_editable = self.shown.access == ProjectAccess::Editable;
        let mut messages = Vec::new();
        let job = match request {
            ProjectRequest::New => {
                let (opening, editor) = (self.next_opening(), Editor::new(Project::default()));
                self.add(OpenProject::new(opening, editor, None));
                None
            }
            ProjectRequest::Show(opening) => {
                self.show(opening);
                None
            }
            ProjectRequest::Close => Some(self.close()),
            ProjectRequest::CloseAll => {
                self.others.clear();
                self.close();
                self.collection.leave();
                Some(FileJob::Note(VersionNote::AllLeft))
            }
            ProjectRequest::Open(file) => Some(FileJob::Read {
                opening: self.next_opening(),
                file,
                open: self.files().collect(),
            }),
            ProjectRequest::Save if is_editable => {
                let file = self.shown.file.clone();
                file.map(|file| self.write(file, None))
            }
            ProjectRequest::SaveAs(file) if self.shown.access.allows_copy() => {
                let original = self.shown.file.clone().filter(|_| !is_editable);
                Some(self.write(file, original))
            }
            ProjectRequest::Attach(note, file) if is_editable => {
                let opening = self.shown.opening;
                Some(FileJob::Attach(NotePlace { opening, note }, file))
            }
            ProjectRequest::ReadImage(image) => Some(FileJob::ReadImage(image)),
            ProjectRequest::Export(file, job) if is_editable || is_whole(&job) => {
                Some(FileJob::Export {
                    file,
                    protected: self.files().map(|(_, file)| file).collect(),
                    job,
                    project: Arc::clone(&self.shown.snapshot.project),
                })
            }
            ProjectRequest::Edit(command) if is_editable => {
                let refused = self.shown.editor.execute(command).err();
                messages.extend(refused.map(ProjectMessage::Refused));
                None
            }
            ProjectRequest::Undo => {
                self.shown.editor.undo();
                None
            }
            ProjectRequest::Redo => {
                self.shown.editor.redo();
                None
            }
            ProjectRequest::Autosave(autosave) => {
                self.autosave = autosave;
                Some(FileJob::Note(VersionNote::Autosave(autosave)))
            }
            ProjectRequest::Languages(languages) => Some(FileJob::Languages(languages)),
            ProjectRequest::OpenVersion(key) => {
                let mut versions = self.versions.iter();
                let version = versions.find(|version| version.key == key);
                let version = version.cloned();
                version.map(|version| FileJob::ReadVersion(self.next_opening(), version))
            }
            ProjectRequest::GiveUp(version) => Some(FileJob::Note(VersionNote::GivenUp(version))),
            ProjectRequest::PreviewImport(file) => Some(FileJob::Preview(file)),
            ProjectRequest::ReadLayout(file) => Some(FileJob::ReadLayout(file)),
            ProjectRequest::ReadVehicles(file) => Some(FileJob::ReadVehicles(file)),
            ProjectRequest::OpenLayout(layout, suggestions) => {
                self.open_layout(&layout, suggestions);
                None
            }
            ProjectRequest::ChangeCatalogue(command) => {
                Some(FileJob::Change(CatalogueChange::Execute(command)))
            }
            ProjectRequest::UndoCatalogue => Some(FileJob::Change(CatalogueChange::Undo)),
            ProjectRequest::RedoCatalogue => Some(FileJob::Change(CatalogueChange::Redo)),
            ProjectRequest::ReadList(request) => Some(FileJob::ReadList(request)),
            ProjectRequest::ChangePrices(command) => {
                Some(FileJob::ChangePrices(PriceChange::Execute(command)))
            }
            ProjectRequest::UndoPrices => Some(FileJob::ChangePrices(PriceChange::Undo)),
            ProjectRequest::RedoPrices => Some(FileJob::ChangePrices(PriceChange::Redo)),
            ProjectRequest::Save
            | ProjectRequest::SaveAs(_)
            | ProjectRequest::Export(..)
            | ProjectRequest::Attach(..)
            | ProjectRequest::Edit(_)
            | _ => None,
        };
        Reaction {
            jobs: job.into_iter().collect(),
            messages,
        }
    }

    /// The time between two versions, or `None` while the user wants none.
    pub(crate) fn autosave_interval(&self) -> Option<Duration> {
        let minutes = self.autosave.interval.minutes().into();
        (self.autosave.switch == AutosaveSwitch::On).then(|| Duration::from_mins(minutes))
    }

    /// Keeps the unsaved changes of every open Project and of the Collection that no version holds
    /// yet.
    pub(crate) fn autosave(&mut self) -> Vec<FileJob> {
        if self.are_files_lost {
            return Vec::new();
        }
        let is_wanted = self.autosave.switch == AutosaveSwitch::On;
        let collection = self.collection.autosave(is_wanted);
        let projects = self.projects();
        let projects = projects.filter_map(|project| project.autosave(is_wanted));
        projects.chain(collection).collect()
    }

    /// Shows a Project that was not open yet, in place of one with which the user has done nothing.
    fn add(&mut self, project: OpenProject) {
        let before = mem::replace(&mut self.shown, project);
        if !before.is_untouched() {
            self.others.push(before);
        }
    }

    /// Shows an open Project.
    fn show(&mut self, opening: u64) {
        let place = self.others.iter().position(|one| one.opening == opening);
        let Some(place) = place else {
            return;
        };
        let project = self.others.remove(place);
        self.others.push(mem::replace(&mut self.shown, project));
        if self.shown.checks == Work::Busy {
            // The checks may have gone on with the Project shown before.
            self.shown.snapshot.state = None;
        }
    }

    /// Puts the shown Project away and shows the one that was shown before it, or an empty one.
    fn close(&mut self) -> FileJob {
        let closed = self.shown.opening;
        let last = self.others.last().map(|project| project.opening);
        if let Some(last) = last {
            self.show(last);
            self.others.pop();
        } else {
            let opening = self.next_opening();
            self.shown = OpenProject::new(opening, Editor::new(Project::default()), None);
        }
        FileJob::Note(VersionNote::Left(closed))
    }

    /// The files of the open Projects.
    fn files(&self) -> impl Iterator<Item = (u64, FileLocation)> {
        let all = self.others.iter().chain([&self.shown]);
        all.filter_map(|project| Some((project.opening, project.file.clone()?)))
    }

    fn write(&self, file: FileLocation, protected: Option<FileLocation>) -> FileJob {
        let shown = &self.shown;
        let others = self
            .files()
            .filter(|(opening, _)| *opening != shown.opening);
        FileJob::Write {
            opening: shown.opening,
            name: open_project::file_stem(&file),
            file,
            protected,
            others: others.map(|(_, file)| file).collect(),
            project: Box::new(shown.editor.project().clone()),
            state: shown.editor.state(),
        }
    }
}

/// Whether what is exported is there even where parts of the Project are missing.
const fn is_whole(job: &ExportJob) -> bool {
    match job {
        ExportJob::Attachment(_) => true,
        ExportJob::Project { .. } | ExportJob::Document { .. } => false,
    }
}
