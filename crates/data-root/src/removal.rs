// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Deleting a data root (ADR-0015 rules 6 and 10).

use std::fs;
use std::io;

use spwk_ports_platform::api::FileLocation;

use crate::error::DataRootError;
use crate::error::Problem;
use crate::layout;
use crate::layout::Content;
use crate::layout::LOCK_FILE;
use crate::layout::PRE_RELEASES;
use crate::lock::Lock;
use crate::program_version::ProgramVersion;

/// Deletes what `version` keeps in `root`: a pre-release its own folder, a release all of `root`
/// with the folders of the pre-releases.
///
/// # Errors
///
/// Returns [`DataRootError`] and deletes nothing when another program uses one of the folders, which
/// the error names, or when the folder is no data root. A file that cannot be deleted ends the
/// removal at that file.
pub(crate) fn remove(root: &FileLocation, version: ProgramVersion) -> Result<(), DataRootError> {
    let folder = layout::folder_of(root, version);
    match layout::inspect(&folder)? {
        Content::Missing => return Ok(()),
        Content::Empty | Content::DataRoot => {}
        Content::Foreign => return Err(DataRootError::new(&folder, Problem::Foreign)),
    }
    let lock = Lock::acquire(&folder)?;
    let mut locked = Vec::new();
    for pre_release in layout::pre_releases(&folder)? {
        // A link and a file go with the folder around them.
        if pre_release.as_path().is_dir() && !pre_release.as_path().is_symlink() {
            let lock = Lock::acquire(&pre_release)?;
            locked.push((pre_release, lock));
        }
    }
    // The data root comes last, so that its pre-releases are gone before it.
    locked.push((folder, lock));
    for (folder, lock) in locked {
        empty_and_remove(&folder, lock)?;
    }
    if version.is_before_first_release() {
        remove_emptied(root)?;
    }
    Ok(())
}

/// Deletes `folder`, in which a pre-release keeps its data below `root`.
pub(crate) fn remove_pre_release(
    root: &FileLocation,
    folder: &FileLocation,
) -> Result<(), DataRootError> {
    if layout::inspect_pre_release(folder)? == Content::Foreign {
        return Err(DataRootError::new(folder, Problem::Foreign));
    }
    let lock = Lock::acquire(folder)?;
    empty_and_remove(folder, lock)?;
    remove_emptied(root)
}

/// Deletes everything in `folder`, then the lock file and at last the folder.
fn empty_and_remove(folder: &FileLocation, lock: Lock) -> Result<(), DataRootError> {
    let fail = |error: io::Error| DataRootError::new(folder, error);
    for entry in fs::read_dir(folder.as_path()).map_err(fail)? {
        let entry = entry.map_err(fail)?;
        if entry.file_name() == LOCK_FILE {
            continue;
        }
        // A link is deleted itself; what it points to is not the program's.
        let deleted = if entry.file_type().map_err(fail)?.is_dir() {
            fs::remove_dir_all(entry.path())
        } else {
            fs::remove_file(entry.path())
        };
        deleted.map_err(fail)?;
    }
    lock.remove(folder)?;
    fs::remove_dir(folder.as_path()).map_err(fail)
}

/// Deletes the folder around the pre-releases, and then `root`, as far as they are empty.
fn remove_emptied(root: &FileLocation) -> Result<(), DataRootError> {
    let around = root.join(PRE_RELEASES);
    match fs::remove_dir(around.as_path()) {
        Ok(()) => {
            // It holds data of a release, or it is empty and has to stay, such as a mount point.
            let _kept = fs::remove_dir(root.as_path());
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::DirectoryNotEmpty => Ok(()),
        Err(error) => Err(DataRootError::new(&around, error)),
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use crate::data_root::DataRoot;

    use super::*;

    const RELEASE: ProgramVersion = ProgramVersion::new("1.0.0");
    const PRE_RELEASE: ProgramVersion = ProgramVersion::new("0.3.0");
    const NEXT_PRE_RELEASE: ProgramVersion = ProgramVersion::new("0.4.0");

    fn open(root: &FileLocation, version: ProgramVersion) -> DataRoot {
        DataRoot::open(&DiskFileService, root, version).unwrap()
    }

    fn fill(root: &FileLocation) {
        for version in [RELEASE, PRE_RELEASE, NEXT_PRE_RELEASE] {
            drop(open(root, version));
            let folder = layout::folder_of(root, version).join("logs");
            fs::create_dir(folder.as_path()).unwrap();
            fs::write(folder.join("a.log").as_path(), "event").unwrap();
        }
    }

    #[test]
    fn a_release_removes_the_whole_data_root() {
        let folder = TestFolder::new();
        let root = folder.location("Spurwerk");
        fill(&root);
        remove(&root, RELEASE).unwrap();
        assert_eq!(folder.names().unwrap(), Vec::<String>::new());
        remove(&root, RELEASE).unwrap();
    }

    #[test]
    fn a_pre_release_removes_only_its_own_folder() {
        let folder = TestFolder::new();
        let root = folder.location("");
        fill(&root);
        remove(&root, PRE_RELEASE).unwrap();
        assert!(!layout::folder_of(&root, PRE_RELEASE).as_path().exists());
        let other = layout::folder_of(&root, NEXT_PRE_RELEASE);
        assert!(other.join("logs").join("a.log").as_path().exists());
        remove(&root, NEXT_PRE_RELEASE).unwrap();
        assert!(!root.join(PRE_RELEASES).as_path().exists());
        assert!(root.join("logs").join("a.log").as_path().exists());
    }

    #[test]
    fn the_last_pre_release_leaves_no_empty_folder() {
        let folder = TestFolder::new();
        let root = folder.location("Spurwerk");
        for version in [PRE_RELEASE, NEXT_PRE_RELEASE] {
            drop(open(&root, version));
        }
        remove(&root, PRE_RELEASE).unwrap();
        assert_eq!(folder.names().unwrap(), ["Spurwerk"]);
        let last = layout::folder_of(&root, NEXT_PRE_RELEASE);
        remove_pre_release(&root, &last).unwrap();
        assert_eq!(folder.names().unwrap(), Vec::<String>::new());
    }

    #[test]
    fn a_folder_in_use_stays_untouched_and_is_named() {
        let folder = TestFolder::new();
        let root = folder.location("Spurwerk");
        fill(&root);
        let running = open(&root, NEXT_PRE_RELEASE);
        let error = remove(&root, RELEASE).unwrap_err();
        assert_eq!(error.problem, Problem::InUse);
        assert_eq!(error.folder, layout::folder_of(&root, NEXT_PRE_RELEASE));
        for version in [RELEASE, PRE_RELEASE, NEXT_PRE_RELEASE] {
            let log = layout::folder_of(&root, version).join("logs").join("a.log");
            assert!(log.as_path().exists());
        }
        drop(running);
        remove(&root, RELEASE).unwrap();
    }

    #[test]
    fn a_folder_with_other_files_is_never_deleted() {
        let folder = TestFolder::new();
        fs::write(folder.location("letter.txt").as_path(), "Dear …").unwrap();
        let error = remove(&folder.location(""), RELEASE).unwrap_err();
        assert_eq!(error.problem, Problem::Foreign);
        assert_eq!(folder.names().unwrap(), ["letter.txt"]);
    }
}
