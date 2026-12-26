// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What is done for a request about backups.

use std::fs;
use std::time::Duration;
use std::time::SystemTime;

use spwk_backup::api::Backup;
use spwk_backup::api::BackupError;
use spwk_backup::api::BackupFile;
use spwk_backup::api::BackupPlan;
use spwk_backup::api::Existing;
use spwk_backup::api::KnownPart;
use spwk_backup::api::Progress;
use spwk_data_root::api::DataRoot;
use spwk_data_root::api::DataRootError;
use spwk_data_root::api::Exchanges;
use spwk_data_root::api::KeptData;
use spwk_data_root::api::Problem;
use spwk_data_root::api::Section;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_storage::api::StoredPart;
use spwk_ui::api::BackupAnswer;
use spwk_ui::api::BackupContents;
use spwk_ui::api::BackupFailure;
use spwk_ui::api::BackupJob;
use spwk_ui::api::BackupRequest;
use spwk_ui::api::DataPart;
use spwk_ui::api::DataRestore;
use spwk_ui::api::ExistingProjects;
use spwk_ui::api::RestoreJob;
use spwk_ui::api::RestoreState;
use spwk_ui::api::SavedProject;

use crate::backup_keeper::Outcome;
use crate::utc_time;

const PROJECT_EXTENSION: &str = "spwk";

/// The parts of the data root that are backed up.
#[derive(Clone, Debug)]
pub(crate) struct BackupPlaces {
    parts: Vec<(DataPart, StoredPart)>,
    exchanges: Exchanges,
    kept: KeptData,
    application_version: &'static str,
}

impl BackupPlaces {
    /// Every part of `data_root` that can be used, and why others cannot.
    pub(crate) fn new(
        data_root: &DataRoot,
        application_version: &'static str,
    ) -> (Self, Vec<DataRootError>) {
        let mut problems = Vec::new();
        let parts = DataPart::ALL.into_iter().filter_map(|part| {
            let (section, schema_version) = section_of(part)?;
            let folder = data_root.section(section);
            let folder = folder.map_err(|error| problems.push(error)).ok()?;
            let stored = StoredPart {
                id: section.folder_name(),
                schema_version,
                folder,
            };
            Some((part, stored))
        });
        let places = Self {
            parts: parts.collect(),
            exchanges: data_root.exchanges(),
            kept: data_root.kept_data(),
            application_version,
        };
        (places, problems)
    }

    /// Nothing but what `kept` names, for backups before it is deleted.
    pub(crate) fn for_removal(kept: KeptData, application_version: &'static str) -> Self {
        Self {
            parts: Vec::new(),
            exchanges: kept.exchanges(),
            kept,
            application_version,
        }
    }

    /// Carries `request` out, for which `opened` is the backup that was opened last.
    pub(crate) fn run(
        &self,
        request: BackupRequest,
        opened: Option<BackupFile>,
        progress: &Progress,
    ) -> Outcome {
        let mut opened = opened;
        let answer = match request {
            BackupRequest::FindProjects(places) => find_projects(&places).map(BackupAnswer::Found),
            BackupRequest::Save(job) => self.save(&job, progress),
            BackupRequest::Look => Ok(BackupAnswer::State(RestoreState {
                is_due: self.exchanges.is_due(),
                can_undo: self.exchanges.has_safety_copy(),
            })),
            BackupRequest::Open(file) => self.open(&file, &mut opened, progress),
            BackupRequest::Restore(job) => match opened.as_mut() {
                Some(backup) => self.restore(backup, &job, progress),
                None => Err(Failure::Told(BackupFailure::Missing)),
            },
            BackupRequest::Undo => self.undo(),
            BackupRequest::CallOff => self.call_off(),
        };
        let answer = answer.unwrap_or_else(Failure::into_answer);
        Outcome { answer, opened }
    }

    fn save(&self, job: &BackupJob, progress: &Progress) -> Result<BackupAnswer, Failure> {
        if self.kept.contains(&NativeFileService, &job.target)? {
            return Err(Failure::Told(BackupFailure::InsideData));
        }
        let of_source = job.source.as_ref().map(|source| self.parts_in(source));
        let parts = of_source.as_ref().unwrap_or(&self.parts).iter();
        let parts = parts.filter(|(part, _)| job.parts.contains(part));
        let parts: Vec<_> = parts.map(|(_, stored)| stored.clone()).collect();
        let since_epoch = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let plan = BackupPlan {
            parts: &parts,
            projects: &job.projects,
            application_version: self.application_version,
            created: since_epoch.map_or(0, |since_epoch| since_epoch.as_secs()),
            progress,
        };
        let left_out = spwk_backup::api::write(&NativeFileService, &job.target, &plan)?;
        Ok(BackupAnswer::Saved {
            file: job.target.name(),
            left_out,
        })
    }

    /// The parts in a folder that is about to be deleted.
    fn parts_in(&self, folder: &FileLocation) -> Vec<(DataPart, StoredPart)> {
        let parts = DataPart::ALL.into_iter().filter_map(|part| {
            let (section, schema_version) = section_of(part)?;
            let stored = StoredPart {
                id: section.folder_name(),
                schema_version,
                folder: self.kept.section(folder, section)?,
            };
            Some((part, stored))
        });
        parts.collect()
    }

    fn open(
        &self,
        file: &FileLocation,
        opened: &mut Option<BackupFile>,
        progress: &Progress,
    ) -> Result<BackupAnswer, Failure> {
        *opened = None;
        let known = self.parts.iter().map(|(_, stored)| KnownPart {
            id: stored.id,
            schema_version: stored.schema_version,
        });
        let known: Vec<_> = known.collect();
        let backup = Backup::open(file, &known, progress)?;
        let parts = backup.parts().iter().filter_map(|summary| {
            let mut parts = self.parts.iter();
            let (part, _) = parts.find(|(_, stored)| stored.id == summary.part.id)?;
            Some((*part, summary.files))
        });
        let projects = backup.projects().into_iter();
        let since_epoch = Duration::from_secs(backup.created());
        let created = SystemTime::UNIX_EPOCH.checked_add(since_epoch);
        let contents = BackupContents {
            date: created.and_then(utc_time::date),
            version: backup.application_version().to_owned(),
            parts: parts.collect(),
            projects: projects
                .map(|project| SavedProject {
                    name: project.name,
                    folder: project.folder,
                })
                .collect(),
        };
        *opened = Some(backup);
        Ok(BackupAnswer::Opened(contents))
    }

    /// Restores the Projects at once and has the next start replace the data of the program.
    fn restore(
        &self,
        backup: &mut BackupFile,
        job: &RestoreJob,
        progress: &Progress,
    ) -> Result<BackupAnswer, Failure> {
        let mut existing = Existing::Keep;
        if let Some(projects) = &job.projects {
            let taken = spwk_backup::api::taken_names(&projects.names, &projects.folder);
            existing = match projects.existing {
                None if !taken.is_empty() => return Ok(BackupAnswer::Taken(taken)),
                None | Some(ExistingProjects::Keep) => Existing::Keep,
                Some(ExistingProjects::Rename) => Existing::Rename,
            };
        }
        let names = job.projects.as_ref().map(|projects| &projects.names[..]);
        let parts = self.parts.iter();
        let parts = parts.filter(|(part, _)| job.parts.contains(part));
        let ids: Vec<_> = parts.map(|(_, stored)| stored.id).collect();
        backup.begin(&ids, names.unwrap_or_default(), progress);

        let data = self.restore_data(backup, &job.parts, progress)?;
        let mut projects = 0;
        if let Some(wanted) = &job.projects {
            let target = (&wanted.folder, existing);
            let files = &NativeFileService;
            let names = &wanted.names;
            let restored =
                spwk_backup::api::restore_projects(files, backup, names, target, progress);
            projects = match restored {
                Ok(count) => count,
                Err(error) => {
                    if data == DataRestore::AtNextStart {
                        self.exchanges.call_off()?;
                    }
                    return Err(error.into());
                }
            };
        }
        Ok(BackupAnswer::Restored { projects, data })
    }

    fn restore_data(
        &self,
        backup: &mut BackupFile,
        wanted: &[DataPart],
        progress: &Progress,
    ) -> Result<DataRestore, Failure> {
        if wanted.is_empty() {
            return Ok(DataRestore::None);
        }
        let prepared = self.prepare_exchange(backup, wanted, progress);
        if prepared.is_err() {
            // What stays of it is in nobody's way.
            let _called_off = self.exchanges.call_off();
        }
        prepared.map(|()| DataRestore::AtNextStart)
    }

    fn prepare_exchange(
        &self,
        backup: &mut BackupFile,
        wanted: &[DataPart],
        progress: &Progress,
    ) -> Result<(), Failure> {
        let mut incoming = self.exchanges.begin()?;
        for part in wanted {
            let Some((section, _)) = section_of(*part) else {
                continue;
            };
            let folder = incoming.section(section)?;
            let id = section.folder_name();
            backup.unpack_part(&NativeFileService, id, &folder, progress)?;
        }
        Ok(incoming.schedule(&NativeFileService)?)
    }

    fn undo(&self) -> Result<BackupAnswer, Failure> {
        self.exchanges.go_back(&NativeFileService)?;
        Ok(BackupAnswer::Restored {
            projects: 0,
            data: DataRestore::AtNextStart,
        })
    }

    fn call_off(&self) -> Result<BackupAnswer, Failure> {
        self.exchanges.call_off()?;
        Ok(BackupAnswer::CalledOff)
    }
}

/// Where the data root keeps `part`, and the version of what is written there.
fn section_of(part: DataPart) -> Option<(Section, u32)> {
    match part {
        DataPart::Settings => Some((
            Section::Settings,
            spwk_store_settings::api::schema_version(),
        )),
        DataPart::Collection => Some((
            Section::Collection,
            spwk_store_collection::api::schema_version(),
        )),
        DataPart::Catalogue => Some((
            Section::Catalogue,
            spwk_store_catalogue::api::SCHEMA_VERSION,
        )),
        DataPart::Prices => Some((Section::Prices, spwk_store_prices::api::SCHEMA_VERSION)),
        DataPart::Languages => Some((Section::Languages, spwk_l10n::api::PACK_SCHEMA)),
        DataPart::Themes => Some((Section::Themes, spwk_theme::api::SCHEMA)),
        _ => None,
    }
}

/// The files among `places` that exist, and the Projects right in the folders among them.
fn find_projects(places: &[FileLocation]) -> Result<Vec<FileLocation>, Failure> {
    let mut projects = Vec::new();
    for place in places {
        let path = place.as_path();
        if path.is_file() {
            projects.push(place.clone());
        } else if path.is_dir() {
            let mut found = Vec::new();
            for entry in fs::read_dir(path).map_err(FileError::from)? {
                let file = entry.map_err(FileError::from)?.path();
                let extension = file.extension();
                let is_project = extension.is_some_and(|one| one == PROJECT_EXTENSION);
                if is_project && file.is_file() {
                    found.push(FileLocation::new(file));
                }
            }
            found.sort_by(|one, other| one.as_path().cmp(other.as_path()));
            projects.extend(found);
        }
    }
    Ok(projects)
}

/// Why a request was not carried out.
enum Failure {
    Backup(BackupError),
    DataRoot(DataRootError),
    Told(BackupFailure),
}

impl From<BackupError> for Failure {
    fn from(error: BackupError) -> Self {
        Self::Backup(error)
    }
}

impl From<DataRootError> for Failure {
    fn from(error: DataRootError) -> Self {
        Self::DataRoot(error)
    }
}

impl From<FileError> for Failure {
    fn from(error: FileError) -> Self {
        Self::Told(file_failure(error))
    }
}

impl Failure {
    fn into_answer(self) -> BackupAnswer {
        BackupAnswer::Failed(match self {
            Self::Told(failure) => failure,
            Self::DataRoot(error) => {
                if let Problem::File(error) = error.problem {
                    file_failure(error)
                } else {
                    BackupFailure::Disk
                }
            }
            Self::Backup(BackupError::Cancelled) => return BackupAnswer::Cancelled,
            Self::Backup(BackupError::File(error)) => file_failure(error),
            Self::Backup(BackupError::NoBackup) => BackupFailure::NoBackup,
            Self::Backup(BackupError::Newer) => BackupFailure::Newer,
            Self::Backup(BackupError::Damaged(names)) => BackupFailure::Damaged(names),
            Self::Backup(BackupError::TooLarge) => BackupFailure::TooLarge,
            Self::Backup(_) => BackupFailure::Disk,
        })
    }
}

const fn file_failure(error: FileError) -> BackupFailure {
    match error {
        FileError::NotFound => BackupFailure::Missing,
        FileError::Denied => BackupFailure::Denied,
        FileError::NoSpace => BackupFailure::NoSpace,
        FileError::TooLarge => BackupFailure::TooLarge,
        FileError::Platform(_) | _ => BackupFailure::Disk,
    }
}
