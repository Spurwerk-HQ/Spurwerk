// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Putting the Projects of a backup into a folder of the user.

use std::fs;
use std::io;
use std::io::Read;
use std::io::Seek;

use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::BackupError;
use crate::file_name;
use crate::progress::Progress;
use crate::reader::Backup;

/// Holds the new files until all of them are whole.
const STAGING: &str = ".spurwerk-restore";

/// What happens to files in the folder that have the name of a Project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Existing {
    /// They stay, and the Projects of the backup with these names are not restored.
    Keep,
    /// They get the first free name beside the restored ones.
    Rename,
}

/// The names of `projects` that are taken in `folder`.
#[must_use]
pub fn taken_names(projects: &[String], folder: &FileLocation) -> Vec<String> {
    let is_taken = |name: &&String| exists(&folder.join(name));
    projects.iter().filter(is_taken).cloned().collect()
}

/// Puts these Projects of `backup` into `folder`; returns how many there were.
///
/// # Errors
///
/// Returns [`BackupError`] when the backup has no such Project or changed since it was opened, or
/// when the disk does not take a file. The folder is then as it was before.
pub fn restore_projects(
    files: &dyn FileService,
    backup: &mut Backup<impl Read + Seek>,
    projects: &[String],
    (folder, existing): (&FileLocation, Existing),
    progress: &Progress,
) -> Result<usize, BackupError> {
    let staging = folder.join(STAGING);
    fs::create_dir(staging.as_path())?;
    let result = stage_and_move(
        files,
        backup,
        projects,
        (folder, &staging, existing),
        progress,
    );
    // A folder that stays here holds nothing that the user has nowhere else.
    let _removed = fs::remove_dir_all(staging.as_path());
    result
}

fn stage_and_move(
    files: &dyn FileService,
    backup: &mut Backup<impl Read + Seek>,
    projects: &[String],
    (folder, staging, existing): (&FileLocation, &FileLocation, Existing),
    progress: &Progress,
) -> Result<usize, BackupError> {
    let mut wanted = projects.to_vec();
    if existing == Existing::Keep {
        wanted.retain(|name| !exists(&folder.join(name)));
    }
    for name in &wanted {
        progress.check()?;
        let content = backup.project(name)?;
        files.save(&staging.join(name), &mut |out| out.write_all(&content))?;
        progress.add(content.len() as u64);
    }
    let mut moved = Vec::new();
    for name in &wanted {
        let target = folder.join(name);
        let result = make_room(&target, folder, &mut moved)
            .and_then(|()| rename(&staging.join(name), &target, &mut moved));
        if let Err(error) = result {
            for (from, to) in moved.iter().rev() {
                // The others still go back if one cannot.
                let _back = fs::rename(to.as_path(), from.as_path());
            }
            return Err(error.into());
        }
    }
    Ok(wanted.len())
}

/// Gives the file at `target` another name if there is one.
fn make_room(
    target: &FileLocation,
    folder: &FileLocation,
    moved: &mut Vec<(FileLocation, FileLocation)>,
) -> io::Result<()> {
    if !exists(target) {
        return Ok(());
    }
    let name = file_name::free(&target.name(), |name| exists(&folder.join(name)));
    rename(target, &folder.join(&name), moved)
}

fn rename(
    from: &FileLocation,
    to: &FileLocation,
    moved: &mut Vec<(FileLocation, FileLocation)>,
) -> io::Result<()> {
    fs::rename(from.as_path(), to.as_path())?;
    moved.push((from.clone(), to.clone()));
    Ok(())
}

/// Whether anything is there, a link that leads nowhere included.
fn exists(place: &FileLocation) -> bool {
    fs::symlink_metadata(place.as_path()).is_ok()
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use super::*;
    use crate::writer;
    use crate::writer::BackupPlan;

    const NAMES: [&str; 2] = ["Attic.spwk", "Harbour.spwk"];

    fn read(folder: &FileLocation, name: &str) -> String {
        fs::read_to_string(folder.join(name).as_path()).unwrap_or_default()
    }

    /// A backup of two Projects, which hold their names, and a folder that already has a harbour.
    fn prepare(folder: &TestFolder) -> (FileLocation, FileLocation) {
        let projects = NAMES.map(|name| {
            let place = folder.location(name);
            fs::write(place.as_path(), name).unwrap();
            place
        });
        let backup = folder.location("all.zip");
        let plan = BackupPlan {
            parts: &[],
            projects: &projects,
            application_version: "0.1.0",
            created: 0,
            progress: &Progress::default(),
        };
        writer::write(&DiskFileService, &backup, &plan).unwrap();
        let target = folder.location("target");
        fs::create_dir(target.as_path()).unwrap();
        fs::write(target.join(NAMES[1]).as_path(), "mine").unwrap();
        (backup, target)
    }

    fn restore(
        (backup, target): &(FileLocation, FileLocation),
        names: &[String],
        existing: Existing,
    ) -> Result<usize, BackupError> {
        let mut backup = Backup::open(backup, &[], &Progress::default()).unwrap();
        restore_projects(
            &DiskFileService,
            &mut backup,
            names,
            (target, existing),
            &Progress::default(),
        )
    }

    #[test]
    fn a_file_of_the_user_is_never_lost() {
        let names = NAMES.map(str::to_owned);
        let folder = TestFolder::new();
        let places = prepare(&folder);
        let target = &places.1;
        assert_eq!(taken_names(&names, target), names[1..]);
        assert_eq!(restore(&places, &names, Existing::Keep), Ok(1));
        assert_eq!(read(target, NAMES[0]), NAMES[0]);
        assert_eq!(read(target, NAMES[1]), "mine");

        assert_eq!(restore(&places, &names[1..], Existing::Rename), Ok(1));
        assert_eq!(read(target, NAMES[1]), NAMES[1]);
        assert_eq!(read(target, "Harbour 2.spwk"), "mine");
        assert_eq!(fs::read_dir(target.as_path()).unwrap().count(), 3);
    }

    #[test]
    fn a_failure_leaves_the_folder_as_it_was() {
        let folder = TestFolder::new();
        let places = prepare(&folder);
        let names = [NAMES[0], NAMES[1], "Gone.spwk"].map(str::to_owned);
        let failed = restore(&places, &names, Existing::Rename);
        assert_eq!(failed, Err(BackupError::NoBackup));
        assert_eq!(read(&places.1, NAMES[1]), "mine");
        assert_eq!(fs::read_dir(places.1.as_path()).unwrap().count(), 1);
    }
}
