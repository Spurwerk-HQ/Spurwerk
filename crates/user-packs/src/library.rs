// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Putting packs into the folder of their kind and taking them out again.

use std::fs;
use std::io;
use std::io::ErrorKind;
use std::io::Write;

use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::PackError;
use crate::error::PackProblem;
use crate::pack::PackContent;
use crate::pack::PackFile;
use crate::pack::PackShape;
use crate::pack::is_file_name;
use crate::pack_folder;
use crate::pack_folder::MAX_PACKS;

/// Marks the folder that a pack is written to before it takes its place. The dot hides it from the
/// reader.
const NEW: &str = ".new-";
/// Marks the folder of the version that is replaced.
const OLD: &str = ".old-";

/// What may be at the destination when an installation is confirmed.
#[derive(Clone, Copy, Debug)]
pub enum InstallTarget<'a> {
    /// Install whether or not a pack exists.
    Any,
    /// No folder may be replaced.
    New,
    /// Replace only the pack that the user reviewed.
    Replace {
        /// How to read the installed files.
        shape: &'a PackShape,
        /// The files at the time of the report.
        original: &'a PackContent,
    },
}

/// Puts `content` in the folder `name` subject to the confirmed destination.
///
/// # Errors
///
/// Returns [`PackProblem`] for an invalid pack name, a changed target or a file error.
pub fn install(
    files: &dyn FileService,
    folder: &FileLocation,
    name: &str,
    content: &[PackFile],
    target: InstallTarget<'_>,
) -> Result<(), PackProblem> {
    check_installation(folder, name, content, target)?;
    let place = folder.join(name);
    let (new, old) = (
        folder.join(&[NEW, name].concat()),
        folder.join(&[OLD, name].concat()),
    );
    delete(&new)?;
    fs::create_dir(new.as_path())?;
    let written = write(files, &new, content).and_then(|()| {
        delete(&old)?;
        let had_old = match target {
            InstallTarget::Any => rename(&place, &old)?,
            InstallTarget::New => {
                if place.as_path().try_exists()? {
                    return Err(PackProblem::TargetChanged);
                }
                false
            }
            InstallTarget::Replace { shape, original } => {
                let current = pack_folder::read_folder(files, &place, shape)?;
                if current != *original || !rename(&place, &old)? {
                    return Err(PackProblem::TargetChanged);
                }
                true
            }
        };
        fs::rename(new.as_path(), place.as_path()).inspect_err(|_| {
            if had_old {
                // The first error is the one to tell.
                let _restored = rename(&old, &place);
            }
        })?;
        Ok(())
    });
    if written.is_err() {
        // The first error is the one to tell; the next installation removes the rest.
        let _deleted = delete(&new);
        return written;
    }
    Ok(delete(&old)?)
}

/// Writes `content` into `folder`, which it makes. After a failure the folder is gone again.
///
/// # Errors
///
/// Returns [`PackProblem`] when something is at the place of the folder already or a file cannot be
/// written.
pub fn create(
    files: &dyn FileService,
    folder: &FileLocation,
    content: &[PackFile],
) -> Result<(), PackProblem> {
    fs::create_dir(folder.as_path())?;
    let written = write(files, folder, content);
    if written.is_err() {
        // The first error is the one to tell.
        let _deleted = delete(folder);
    }
    written
}

/// Takes the pack `name` out of `folder`; one that is not there is no error.
///
/// # Errors
///
/// Returns [`PackProblem`] when `name` is no plain name of a folder or the pack cannot be deleted.
pub fn remove(folder: &FileLocation, name: &str) -> Result<(), PackProblem> {
    check_name(name)?;
    let old = folder.join(&[OLD, name].concat());
    // A new version beside an old one means a replacement to undo, which this is not.
    delete(&folder.join(&[NEW, name].concat()))?;
    delete(&old)?;
    // Under its new name the pack is gone at once, even if deleting its files takes long or fails.
    rename(&folder.join(name), &old)?;
    Ok(delete(&old)?)
}

/// Checks the pack name and its relative paths for portable storage.
///
/// # Errors
///
/// Returns [`PackProblem::ForbiddenName`] for a disallowed name or path.
pub fn check_pack_names(name: &str, content: &[PackFile]) -> Result<(), PackProblem> {
    check_name(name)?;
    for file in content {
        check_name(&file.name)?;
        if !spwk_ports_storage::api::is_portable_path(&format!("{name}/{}", file.name)) {
            return Err(PackProblem::ForbiddenName);
        }
    }
    Ok(())
}

/// Checks the destination again immediately before staging the files.
///
/// # Errors
///
/// Rejects non-portable names, collisions, changed targets and new IDs at capacity.
pub fn check_installation(
    folder: &FileLocation,
    name: &str,
    content: &[PackFile],
    target: InstallTarget<'_>,
) -> Result<(), PackProblem> {
    check_pack_names(name, content)?;
    let mut count = 0;
    let mut replaces = false;
    for entry in fs::read_dir(folder.as_path())? {
        let entry = entry?;
        let file_name = entry.file_name();
        let Some(existing) = file_name.to_str().filter(|value| !value.starts_with('.')) else {
            continue;
        };
        let is_folder = entry.file_type()?.is_dir();
        if name.eq_ignore_ascii_case(existing) {
            if name != existing || !is_folder {
                return Err(PackProblem::NameConflict);
            }
            replaces = true;
        }
        if is_folder {
            count += 1;
        }
    }
    match target {
        InstallTarget::New if replaces => return Err(PackProblem::TargetChanged),
        InstallTarget::Replace { .. } if !replaces => return Err(PackProblem::TargetChanged),
        InstallTarget::Any | InstallTarget::New | InstallTarget::Replace { .. } => {}
    }
    if !replaces && count >= MAX_PACKS {
        return Err(PackProblem::TooManyPacks);
    }
    Ok(())
}

/// Checks that a pack stays in its folder and is not hidden.
fn check_name(name: &str) -> Result<(), PackProblem> {
    if is_file_name(name) && !name.starts_with('.') {
        Ok(())
    } else {
        Err(PackProblem::ForbiddenName)
    }
}

fn write(
    files: &dyn FileService,
    folder: &FileLocation,
    content: &[PackFile],
) -> Result<(), PackProblem> {
    for file in content {
        check_name(&file.name)?;
        let mut write = |output: &mut dyn Write| output.write_all(&file.content);
        files.save(&folder.join(&file.name), &mut write)?;
    }
    Ok(())
}

/// Renames a folder and tells whether it was there.
fn rename(from: &FileLocation, to: &FileLocation) -> io::Result<bool> {
    is_there(fs::rename(from.as_path(), to.as_path()))
}

fn delete(folder: &FileLocation) -> io::Result<()> {
    is_there(fs::remove_dir_all(folder.as_path())).map(|_| ())
}

fn is_there(done: io::Result<()>) -> io::Result<bool> {
    match done {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Gives each pack back whose replacement was interrupted between taking the old version away and
/// putting the new one there, and tells those for which that fails.
pub(crate) fn recover(folder: &FileLocation) -> io::Result<Vec<PackError>> {
    let mut stuck = Vec::new();
    for entry in fs::read_dir(folder.as_path())? {
        let old = entry?.file_name();
        let Some(name) = old.to_str().and_then(|old| old.strip_prefix(OLD)) else {
            continue;
        };
        let place = folder.join(name);
        let new = folder.join(&[NEW, name].concat());
        let is_interrupted = !place.as_path().exists() && new.as_path().exists();
        if check_name(name).is_ok()
            && is_interrupted
            && let Err(error) = fs::rename(folder.as_path().join(&old), place.as_path())
        {
            stuck.push(PackError {
                name: name.to_owned(),
                problem: error.into(),
            });
        }
    }
    Ok(stuck)
}
#[cfg(test)]
mod tests {
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use super::*;

    fn file(name: &str, text: &str) -> PackFile {
        PackFile {
            name: name.to_owned(),
            content: text.as_bytes().to_vec(),
        }
    }

    fn put(folder: &TestFolder, name: &str, files: &[PackFile]) -> Result<(), PackProblem> {
        install(
            &DiskFileService,
            &folder.location(""),
            name,
            files,
            InstallTarget::Any,
        )
    }

    fn content(folder: &TestFolder, path: &str) -> Option<String> {
        fs::read_to_string(folder.path().join(path)).ok()
    }

    #[test]
    fn new_names_cannot_shadow_another_pack_or_a_device() {
        let folder = TestFolder::new();
        let profile = "profile.theme.toml";
        put(&folder, "Night_1.2", &[file(profile, "first")]).unwrap();
        for name in ["night_1.2", "NUL", "lpt1.profile", "night."] {
            assert!(
                put(&folder, name, &[file(profile, "second")]).is_err(),
                "{name}"
            );
        }
        assert_eq!(folder.names().unwrap(), ["Night_1.2"]);
        assert_eq!(
            content(&folder, "Night_1.2/profile.theme.toml").as_deref(),
            Some("first")
        );
    }

    #[test]
    fn a_full_library_accepts_replacement_but_no_extra_identity() {
        let folder = TestFolder::new();
        for index in 0..MAX_PACKS {
            fs::create_dir(folder.path().join(format!("pack-{index}"))).unwrap();
        }
        let profile = file("profile.theme.toml", "second");
        put(&folder, "pack-0", std::slice::from_ref(&profile)).unwrap();
        assert_eq!(
            put(&folder, "extra", &[profile]),
            Err(PackProblem::TooManyPacks)
        );
        assert!(!folder.path().join("extra").exists());
    }

    #[test]
    fn an_update_replaces_the_whole_pack() {
        let folder = TestFolder::new();
        put(
            &folder,
            "night",
            &[file("profile.theme.toml", "1"), file("notice.txt", "")],
        )
        .unwrap();
        put(&folder, "night", &[file("profile.theme.toml", "2")]).unwrap();
        assert_eq!(
            content(&folder, "night/profile.theme.toml").as_deref(),
            Some("2")
        );
        assert_eq!(content(&folder, "night/notice.txt"), None);
        assert_eq!(folder.names().unwrap(), ["night"]);
    }

    #[test]
    fn a_failed_update_leaves_the_old_version() {
        let folder = TestFolder::new();
        put(&folder, "night", &[file("profile.theme.toml", "1")]).unwrap();
        let refused = put(
            &folder,
            "night",
            &[file("profile.theme.toml", "2"), file("../out", "")],
        );
        assert_eq!(refused, Err(PackProblem::ForbiddenName));
        assert_eq!(
            content(&folder, "night/profile.theme.toml").as_deref(),
            Some("1")
        );
        assert_eq!(folder.names().unwrap(), ["night"]);
    }

    #[test]
    fn a_new_folder_is_whole_or_not_there() {
        let folder = TestFolder::new();
        let made = |name: &str, content: &[PackFile]| {
            create(&DiskFileService, &folder.location(name), content)
        };
        assert_eq!(made("template", &[file("profile.theme.toml", "1")]), Ok(()));
        let taken = made("template", &[file("profile.theme.toml", "2")]);
        assert!(matches!(taken, Err(PackProblem::File(_))));
        let text = content(&folder, "template/profile.theme.toml");
        assert_eq!(text.as_deref(), Some("1"));
        let broken = made("other", &[file("a", ""), file("..", "")]);
        assert_eq!(broken, Err(PackProblem::ForbiddenName));
        assert_eq!(folder.names().unwrap(), ["template"]);
    }

    #[test]
    fn only_a_pack_in_the_folder_is_removed() {
        let folder = TestFolder::new();
        put(&folder, "night", &[file("profile.theme.toml", "1")]).unwrap();
        for name in ["", ".", "..", "../night", ".night", "a/b"] {
            assert_eq!(
                remove(&folder.location(""), name),
                Err(PackProblem::ForbiddenName)
            );
            assert_eq!(put(&folder, name, &[]), Err(PackProblem::ForbiddenName));
        }
        assert_eq!(remove(&folder.location(""), "day"), Ok(()));
        assert_eq!(folder.names().unwrap(), ["night"]);
        assert_eq!(remove(&folder.location(""), "night"), Ok(()));
        assert_eq!(folder.names().unwrap(), Vec::<String>::new());
    }

    #[test]
    fn an_interrupted_update_gives_the_old_version_back() {
        let folder = TestFolder::new();
        put(&folder, "night", &[file("profile.theme.toml", "1")]).unwrap();
        let place = |name: &str| folder.path().join(name);
        fs::rename(place("night"), place(".old-night")).unwrap();
        fs::create_dir(place(".new-night")).unwrap();
        // One that was being removed stays gone.
        fs::create_dir(place(".old-day")).unwrap();
        assert_eq!(recover(&folder.location("")).unwrap(), []);
        assert_eq!(
            content(&folder, "night/profile.theme.toml").as_deref(),
            Some("1")
        );
        assert!(!place("day").exists());
    }

    /// A folder with an open file cannot be renamed on Windows.
    #[cfg(windows)]
    #[test]
    fn a_pack_that_cannot_be_given_back_is_told() {
        let folder = TestFolder::new();
        for name in ["night", "day"] {
            put(&folder, name, &[file("theme.toml", "1")]).unwrap();
            let place = |mark: &str| folder.path().join([mark, name].concat());
            fs::rename(place(""), place(OLD)).unwrap();
            fs::create_dir(place(NEW)).unwrap();
        }
        let _open = fs::File::open(folder.path().join(".old-night/theme.toml")).unwrap();
        let stuck = recover(&folder.location("")).unwrap();
        let stuck: Vec<_> = stuck.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(stuck, ["night"]);
        assert_eq!(content(&folder, "day/theme.toml").as_deref(), Some("1"));
    }

    #[test]
    fn a_removed_pack_stays_gone() {
        let folder = TestFolder::new();
        put(&folder, "night", &[file("theme.toml", "1")]).unwrap();
        let place = |name: &str| folder.path().join(name);
        fs::create_dir(place(".new-night")).unwrap();
        remove(&folder.location(""), "night").unwrap();
        // Deleting its files was interrupted.
        fs::create_dir(place(".old-night")).unwrap();
        assert_eq!(recover(&folder.location("")).unwrap(), []);
        assert!(!place("night").exists());
    }
}
