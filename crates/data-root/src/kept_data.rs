// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a removal can delete (ADR-0015 rules 5, 6 and 10).

use std::fs;
use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::DataRootError;
use crate::error::Problem;
use crate::exchange::Exchanges;
use crate::layout;
use crate::layout::Content;
use crate::layout::Section;
use crate::lock;
use crate::override_list;
use crate::program_version::ProgramVersion;
use crate::removal;

/// The data that Spurwerk keeps on this computer, seen from one data root.
///
/// It holds no lock, so a copy may go to another thread.
#[derive(Clone, Debug)]
pub struct KeptData {
    folder: FileLocation,
    root: FileLocation,
    version: ProgramVersion,
}

/// A folder with data of Spurwerk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptFolder {
    /// Where it is.
    pub folder: FileLocation,
    /// How much a removal would free, as far as the files can be read.
    pub bytes: u64,
    /// Why it cannot be deleted now.
    pub obstacle: Option<Problem>,
}

impl KeptData {
    /// The data as `version` sees it from `root`; changes nothing.
    #[must_use]
    pub fn new(root: &FileLocation, version: ProgramVersion) -> Self {
        Self {
            folder: layout::folder_of(root, version),
            root: root.clone(),
            version,
        }
    }

    /// The folder of this version, if there is one. Deleting that of a release takes the
    /// [pre-releases](Self::pre_releases) with it.
    #[must_use]
    pub fn own(&self) -> Option<KeptFolder> {
        let folder = self.folder.clone();
        folder.as_path().exists().then(|| KeptFolder {
            bytes: bytes_in(&folder),
            obstacle: obstacle(&folder, layout::inspect(&folder)),
            folder,
        })
    }

    /// Whether deleting the [own](Self::own) folder takes the pre-releases with it.
    #[must_use]
    pub fn takes_pre_releases(&self) -> bool {
        !self.version.is_before_first_release()
    }

    /// Exchanges whole sections of the own folder for others at the next start.
    #[must_use]
    pub fn exchanges(&self) -> Exchanges {
        Exchanges::new(self.folder.clone())
    }

    /// The folders of all pre-releases but the running one, in the order of their names.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when the folder with them cannot be read.
    pub fn pre_releases(&self) -> Result<Vec<KeptFolder>, DataRootError> {
        let folders = self.other_pre_releases()?.into_iter();
        let folders = folders.map(|folder| KeptFolder {
            bytes: bytes_in(&folder),
            obstacle: obstacle(&folder, layout::inspect_pre_release(&folder)),
            folder,
        });
        Ok(folders.collect())
    }

    /// The data roots that the user chose instead of this one and that hold data of this version.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when their list cannot be read.
    pub fn overrides(&self, files: &dyn FileService) -> Result<Vec<KeptFolder>, DataRootError> {
        let folders = override_list::read(files, &self.folder)?.into_iter();
        let folders = folders.filter_map(|folder| {
            let folder = FileLocation::new(folder);
            let used = layout::folder_of(&folder, self.version);
            used.as_path().exists().then(|| KeptFolder {
                bytes: bytes_in(&used),
                obstacle: obstacle(&used, layout::inspect(&used)),
                folder,
            })
        });
        Ok(folders.collect())
    }

    /// Deletes the [own](Self::own) folder, one of the [pre-releases](Self::pre_releases), or what
    /// this version keeps in one of the [overrides](Self::overrides).
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] and deletes nothing when `folder` is none of them, holds
    /// something else or is in use. A file that cannot be deleted ends the removal at that file.
    pub fn remove(
        &self,
        files: &dyn FileService,
        folder: &FileLocation,
    ) -> Result<(), DataRootError> {
        if *folder == self.folder {
            return removal::remove(&self.root, self.version);
        }
        if self.other_pre_releases()?.contains(folder) {
            return removal::remove_pre_release(&self.root, folder);
        }
        let overrides = override_list::read(files, &self.folder)?;
        if overrides.contains(&folder.as_path().to_path_buf()) {
            return removal::remove(folder, self.version);
        }
        Err(DataRootError::new(folder, Problem::Foreign))
    }

    /// Where `folder`, one of those that [`remove`](Self::remove) can delete, keeps the data of
    /// `section`, if there is any.
    #[must_use]
    pub fn section(&self, folder: &FileLocation, section: Section) -> Option<FileLocation> {
        let is_pre_release =
            folder.as_path().parent() == Some(self.pre_releases_folder().as_path());
        let used = if is_pre_release || *folder == self.folder {
            folder.clone()
        } else {
            layout::folder_of(folder, self.version)
        };
        let section = used.join(section.folder_name());
        section.as_path().is_dir().then_some(section)
    }

    /// Whether `place` lies in a folder that a removal can delete, also through a link.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when the folder of `place` is missing or cannot be read.
    pub fn contains(
        &self,
        files: &dyn FileService,
        place: &FileLocation,
    ) -> Result<bool, DataRootError> {
        let parent = place.as_path().parent().unwrap_or(place.as_path());
        let parent = FileLocation::new(parent.to_owned());
        let whole = |folder: &FileLocation| {
            let whole = fs::canonicalize(folder.as_path());
            whole.map_err(|error| DataRootError::new(folder, error))
        };
        let place = whole(&parent)?;
        let mut folders = vec![whole(&self.root)?];
        // A damaged list or a folder that is gone names nothing that could be deleted.
        let overrides = override_list::read(files, &self.folder).unwrap_or_default();
        folders.extend(
            overrides
                .iter()
                .filter_map(|one| fs::canonicalize(one).ok()),
        );
        Ok(folders.iter().any(|folder| place.starts_with(folder)))
    }

    fn pre_releases_folder(&self) -> FileLocation {
        self.root.join(layout::PRE_RELEASES)
    }

    fn other_pre_releases(&self) -> Result<Vec<FileLocation>, DataRootError> {
        let mut folders = layout::pre_releases(&self.root)?;
        folders.retain(|folder| *folder != self.folder);
        folders.sort_by(|one, other| one.as_path().cmp(other.as_path()));
        Ok(folders)
    }
}

/// Why `folder` with this content cannot be deleted now.
fn obstacle(folder: &FileLocation, content: Result<Content, DataRootError>) -> Option<Problem> {
    match content {
        Err(error) => Some(error.problem),
        Ok(Content::Foreign) => Some(Problem::Foreign),
        Ok(Content::Missing | Content::Empty | Content::DataRoot) => {
            lock::is_held(folder).then_some(Problem::InUse)
        }
    }
}

/// The size of all files below `folder`; links and what cannot be read count nothing.
fn bytes_in(folder: &FileLocation) -> u64 {
    let mut bytes = 0;
    let mut folders: Vec<PathBuf> = vec![folder.as_path().to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        for entry in entries {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_dir() {
                folders.push(entry.path());
            } else if metadata.is_file() {
                bytes += metadata.len();
            }
        }
    }
    bytes
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use crate::data_root::DataRoot;
    use crate::override_list::record_override;

    use super::*;

    const RELEASE: ProgramVersion = ProgramVersion::new("1.0.0");
    const OLD: ProgramVersion = ProgramVersion::new("0.3.0");
    const PRESENT: ProgramVersion = ProgramVersion::new("0.4.0");

    fn open(root: &FileLocation, version: ProgramVersion) -> DataRoot {
        DataRoot::open(&DiskFileService, root, version).unwrap()
    }

    /// Puts ten bytes into the log of `version`.
    fn fill(root: &FileLocation, version: ProgramVersion) {
        let logs = open(root, version).section(Section::Logs).unwrap();
        fs::write(logs.join("a.log").as_path(), "0123456789").unwrap();
    }

    fn names(folders: &[KeptFolder]) -> Vec<String> {
        folders.iter().map(|one| one.folder.name()).collect()
    }

    #[test]
    fn other_pre_releases_are_found_with_their_size() {
        let folder = TestFolder::new();
        let root = folder.location("root");
        fill(&root, OLD);
        let present = open(&root, PRESENT);
        let kept = present.kept_data();
        let own = kept.own().unwrap();
        assert_eq!(own.folder.name(), "0.4.0");
        assert_eq!(own.obstacle, Some(Problem::InUse));
        drop(present);
        assert_eq!(kept.own().unwrap().obstacle, None);
        let others = kept.pre_releases().unwrap();
        assert_eq!(names(&others), ["0.3.0"]);
        let marker = "schema = 1\n".len();
        let expected = u64::try_from(marker + 10).unwrap();
        assert!(
            others
                .iter()
                .all(|one| one.bytes == expected && one.obstacle.is_none())
        );
    }

    #[test]
    fn a_pre_release_in_use_or_with_other_files_stays_and_says_why() {
        let folder = TestFolder::new();
        let root = folder.location("root");
        let running = open(&root, OLD);
        let present = open(&root, PRESENT);
        let album = root.join(layout::PRE_RELEASES).join("album");
        fs::create_dir(album.as_path()).unwrap();
        fs::write(album.join("1.flac").as_path(), "").unwrap();
        let kept = present.kept_data();
        let others = kept.pre_releases().unwrap();
        let problems: Vec<_> = others.iter().map(|one| one.obstacle).collect();
        assert_eq!(names(&others), ["0.3.0", "album"]);
        assert_eq!(problems, [Some(Problem::InUse), Some(Problem::Foreign)]);
        for (one, problem) in others.iter().zip(problems) {
            let error = kept.remove(&DiskFileService, &one.folder).unwrap_err();
            assert_eq!(Some(error.problem), problem);
            assert!(one.folder.as_path().exists());
        }
        drop(running);
        kept.remove(&DiskFileService, &layout::folder_of(&root, OLD))
            .unwrap();
        assert_eq!(names(&kept.pre_releases().unwrap()), ["album"]);
    }

    #[test]
    fn the_last_other_pre_release_leaves_no_folder_behind() {
        let folder = TestFolder::new();
        let root = folder.location("root");
        fill(&root, OLD);
        let release = open(&root, RELEASE);
        let kept = release.kept_data();
        kept.remove(&DiskFileService, &layout::folder_of(&root, OLD))
            .unwrap();
        assert!(!root.join(layout::PRE_RELEASES).as_path().exists());
        assert_eq!(kept.pre_releases(), Ok(Vec::new()));
    }

    #[test]
    fn a_removal_deletes_what_this_version_keeps_in_an_override() {
        let folder = TestFolder::new();
        let (home, other) = (folder.location("home"), folder.location("other"));
        let present = open(&home, PRESENT);
        fill(&other, OLD);
        fill(&other, PRESENT);
        record_override(&DiskFileService, &home, &other, PRESENT).unwrap();
        let kept = present.kept_data();
        assert_eq!(names(&kept.overrides(&DiskFileService).unwrap()), ["other"]);
        let logs = kept.section(&other, Section::Logs).unwrap();
        assert!(logs.join("a.log").as_path().exists());
        kept.remove(&DiskFileService, &other).unwrap();
        assert_eq!(kept.overrides(&DiskFileService), Ok(Vec::new()));
        assert!(layout::folder_of(&other, OLD).as_path().exists());
    }

    #[test]
    fn only_folders_that_were_found_can_be_deleted() {
        let folder = TestFolder::new();
        let present = open(&folder.location("home"), PRESENT);
        fill(&folder.location("strange"), PRESENT);
        let kept = present.kept_data();
        let own = kept.own().unwrap().folder;
        for (place, problem) in [
            (folder.location("strange"), Problem::Foreign),
            (own.clone(), Problem::InUse),
        ] {
            let error = kept.remove(&DiskFileService, &place).unwrap_err();
            assert_eq!(error.problem, problem);
            assert!(place.as_path().exists());
        }
        drop(present);
        kept.remove(&DiskFileService, &own).unwrap();
        assert_eq!(kept.own(), None);
    }

    #[test]
    fn places_in_folders_that_can_be_deleted_are_known() {
        let folder = TestFolder::new();
        let (home, other) = (folder.location("home"), folder.location("other"));
        let present = open(&home, PRESENT);
        drop(open(&other, PRESENT));
        record_override(&DiskFileService, &home, &other, PRESENT).unwrap();
        let kept = present.kept_data();
        let contains = |place: &str| kept.contains(&DiskFileService, &folder.location(place));
        assert_eq!(contains("home/a.zip"), Ok(true));
        assert_eq!(contains("other/../home/a.zip"), Ok(true));
        assert_eq!(contains("other/a.zip"), Ok(true));
        assert_eq!(contains("a.zip"), Ok(false));
        assert!(contains("missing/a.zip").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn what_a_link_points_to_is_never_deleted() {
        let folder = TestFolder::new();
        let root = folder.location("root");
        fill(&folder.location("elsewhere"), RELEASE);
        let release = open(&root, RELEASE);
        let pre_releases = root.join(layout::PRE_RELEASES);
        fs::create_dir(pre_releases.as_path()).unwrap();
        let link = pre_releases.join("0.3.0");
        std::os::unix::fs::symlink(folder.path().join("elsewhere"), link.as_path()).unwrap();
        let kept = release.kept_data();
        let error = kept.remove(&DiskFileService, &link).unwrap_err();
        assert_eq!(error.problem, Problem::Foreign);
        drop(release);
        removal::remove(&root, RELEASE).unwrap();
        assert!(!root.as_path().exists());
        assert!(folder.path().join("elsewhere/logs/a.log").exists());
    }
}
