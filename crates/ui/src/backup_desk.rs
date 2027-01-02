// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window needs to back up and restore the data of the user (R-NF-17).

use std::fmt::Debug;

use spwk_document::api::Date;
use spwk_ports_platform::api::FileLocation;

/// Works on backups without making the window wait for the disk.
pub trait BackupDesk: Debug {
    /// Begins to carry `request` out and returns at once; the window asks one after another.
    fn ask(&mut self, request: BackupRequest);

    /// What became of the last request, once; `None` while it is not known.
    fn take_answer(&mut self) -> Option<BackupAnswer>;

    /// How much of the last request is done, in per cent.
    fn percent(&self) -> u8;

    /// Asks for the end of the last request, which still gets its answer.
    fn cancel(&mut self);
}

/// Data of the program that is backed up and restored as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DataPart {
    /// The settings.
    Settings,
    /// What the user owns.
    Collection,
    /// What the user added to the Catalogue.
    Catalogue,
    /// The prices of the user.
    Prices,
    /// The languages of the user.
    Languages,
    /// The themes of the user.
    Themes,
}

impl DataPart {
    /// Every part in the order in which the user reads them.
    pub const ALL: [Self; 6] = [
        Self::Settings,
        Self::Collection,
        Self::Catalogue,
        Self::Prices,
        Self::Languages,
        Self::Themes,
    ];
}

/// What the window asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackupRequest {
    /// Looks which of these files exist and which Projects these folders hold.
    FindProjects(Vec<FileLocation>),
    /// Saves a backup.
    Save(BackupJob),
    /// Looks whether a restore is due or can be undone.
    Look,
    /// Opens a backup, checks all of it and changes nothing.
    Open(FileLocation),
    /// Restores from the backup that was opened last.
    Restore(RestoreJob),
    /// Brings back at the next start what the last restore replaced.
    Undo,
    /// Gives up what is due at the next start.
    CallOff,
}

/// What goes into a backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupJob {
    /// The folder with the data, unless it is that of the running program.
    pub source: Option<FileLocation>,
    /// The file of the backup.
    pub target: FileLocation,
    /// The data of the program.
    pub parts: Vec<DataPart>,
    /// The files of Projects.
    pub projects: Vec<FileLocation>,
}

/// What is restored from a backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreJob {
    /// The data of the program, which takes effect at the next start.
    pub parts: Vec<DataPart>,
    /// The Projects, which are restored at once.
    pub projects: Option<ProjectRestore>,
}

/// The Projects that are restored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectRestore {
    /// Their names in the backup.
    pub names: Vec<String>,
    /// Where they go.
    pub folder: FileLocation,
    /// What happens to files with these names; `None` until the user was asked.
    pub existing: Option<ExistingProjects>,
}

/// What happens to files that have the name of a restored Project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExistingProjects {
    /// They stay, and the Projects with these names are not restored.
    Keep,
    /// They get another name.
    Rename,
}

/// What became of a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackupAnswer {
    /// These files of Projects exist.
    Found(Vec<FileLocation>),
    /// The backup is saved.
    Saved {
        /// The name of its file.
        file: String,
        /// Files that no other platform could take, so that they are not in it.
        left_out: Vec<String>,
    },
    /// How it stands with earlier restores.
    State(RestoreState),
    /// The backup is whole and holds this.
    Opened(BackupContents),
    /// Nothing is restored yet, because the folder already has files with these names.
    Taken(Vec<String>),
    /// The restore is done as far as it can be now.
    Restored {
        /// How many Projects there are again.
        projects: usize,
        /// When the data of the program is replaced.
        data: DataRestore,
    },
    /// Nothing is due at the next start any more.
    CalledOff,
    /// The user ended the request, and nothing changed.
    Cancelled,
    /// Nothing changed, for this reason.
    Failed(BackupFailure),
}

/// Whether data of the program is replaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataRestore {
    /// It stays.
    None,
    /// It is replaced when the program starts next.
    AtNextStart,
}

/// How it stands with earlier restores.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RestoreState {
    /// Whether one is due at the next start.
    pub is_due: bool,
    /// Whether the data that the last one replaced is kept.
    pub can_undo: bool,
}

/// What a backup holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupContents {
    /// The day on which it was made, unless its time is out of range.
    pub date: Option<Date>,
    /// The version of the program that made it.
    pub version: String,
    /// The data of the program with the number of files.
    pub parts: Vec<(DataPart, usize)>,
    /// The Projects.
    pub projects: Vec<SavedProject>,
}

/// A Project in a backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedProject {
    /// The name of its file.
    pub name: String,
    /// The folder where it was.
    pub folder: String,
}

/// Why nothing was done.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackupFailure {
    /// The backup would lie among the data that it saves.
    InsideData,
    /// The file is no backup or is cut off.
    NoBackup,
    /// A newer version of the program made the backup.
    Newer,
    /// These files in the backup are damaged.
    Damaged(Vec<String>),
    /// There is more to save than a backup holds.
    TooLarge,
    /// The disk is full.
    NoSpace,
    /// The user may not use a file or a folder.
    Denied,
    /// A file or a folder is no longer there.
    Missing,
    /// The disk does not do what it should.
    Disk,
}
