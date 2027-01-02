// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Files on the local disk.

use std::fs;
use std::fs::File;
use std::fs::Metadata;
use std::io;
use std::io::BufWriter;
use std::io::ErrorKind;
use std::io::Read;
use std::path::Path;
use std::path::PathBuf;
use std::process;

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_platform::api::Place;
use spwk_ports_platform::api::WriteContent;
use spwk_shared_kernel::api::MessageId;

/// How many names for a temporary file are tried before giving up.
const NAME_ATTEMPTS: u32 = 100;

/// Files on the local disk, saved through a temporary file beside them and a rename.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeFileService;

impl NativeFileService {
    /// What this service says about itself in the component list.
    pub const DESCRIPTOR: ComponentDescriptor = ComponentDescriptor {
        id: ComponentId::new("platform.files"),
        name: MessageId::new("platform-files"),
        description: MessageId::new("platform-files-description"),
        extension_point: ExtensionPoint::PlatformService,
        origin: Origin::BuiltIn,
    };
}

impl FileService for NativeFileService {
    fn read(&self, file: &FileLocation, limit: ByteLimit) -> Result<Vec<u8>, FileError> {
        let mut content = Vec::new();
        // One byte more than allowed shows that the file is too large, even while it grows.
        let mut reader = File::open(file.as_path())?.take(limit.get().saturating_add(1));
        reader.read_to_end(&mut content)?;
        if u64::try_from(content.len()).is_ok_and(|length| length <= limit.get()) {
            Ok(content)
        } else {
            Err(FileError::TooLarge)
        }
    }

    fn save(&self, file: &FileLocation, write: &mut WriteContent<'_>) -> Result<(), FileError> {
        let target = Target::find(file.as_path())?;
        let (temporary, file) = TemporaryFile::create_beside(&target.path)?;
        let mut buffer = BufWriter::new(file);
        write(&mut buffer)?;
        let file = buffer
            .into_inner()
            .map_err(io::IntoInnerError::into_error)?;
        if let Some(metadata) = &target.metadata {
            file.set_permissions(metadata.permissions())?;
        }
        file.sync_all()?;
        drop(file);
        temporary.replace(&target.path)?;
        Ok(())
    }

    fn is_same_file(&self, one: &FileLocation, other: &FileLocation) -> bool {
        let places = (
            fs::canonicalize(one.as_path()),
            fs::canonicalize(other.as_path()),
        );
        matches!(places, (Ok(one), Ok(other)) if one == other)
    }

    fn find(&self, place: &FileLocation) -> Result<Place, FileError> {
        let path = place.as_path();
        match fs::metadata(path) {
            Ok(metadata) if metadata.is_dir() => Ok(Place::Folder),
            Ok(_) => Ok(Place::File),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let folder = path.parent().ok_or(FileError::NotFound)?;
                fs::metadata(folder)?;
                Ok(Place::Free)
            }
            Err(error) => Err(error.into()),
        }
    }
}

/// The file that a save replaces or creates.
struct Target {
    path: PathBuf,
    /// Of the old file, if there is one.
    metadata: Option<Metadata>,
}

impl Target {
    /// Follows symbolic links, so that a save replaces the file and not the link.
    fn find(path: &Path) -> Result<Self, FileError> {
        match fs::canonicalize(path) {
            Ok(path) => {
                let metadata = fs::metadata(&path)?;
                if metadata.is_dir() {
                    return Err(FileError::Platform(ErrorKind::IsADirectory));
                }
                if metadata.permissions().readonly() {
                    return Err(FileError::Denied);
                }
                Ok(Self {
                    path,
                    metadata: Some(metadata),
                })
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self {
                path: path.to_path_buf(),
                metadata: None,
            }),
            Err(error) => Err(error.into()),
        }
    }
}

/// A file that disappears unless it replaces the target.
struct TemporaryFile {
    path: PathBuf,
}

impl TemporaryFile {
    /// Creates a new, empty file in the folder of `target`, where a rename stays atomic.
    fn create_beside(target: &Path) -> io::Result<(Self, File)> {
        let name = target.file_name().ok_or(ErrorKind::InvalidFilename)?;
        for attempt in 0..NAME_ATTEMPTS {
            let mut temporary = name.to_os_string();
            temporary.push(format!(".{}-{attempt}.tmp", process::id()));
            let path = target.with_file_name(temporary);
            match File::create_new(&path) {
                Ok(file) => return Ok((Self { path }, file)),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(ErrorKind::AlreadyExists.into())
    }

    fn replace(self, target: &Path) -> io::Result<()> {
        fs::rename(&self.path, target)?;
        sync_folder_of(target)
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        // After a successful rename there is nothing left to remove.
        let _removed = fs::remove_file(&self.path);
    }
}

/// Makes the rename survive a power failure; Windows offers this for no folder.
fn sync_folder_of(file: &Path) -> io::Result<()> {
    match file.parent() {
        Some(folder) if cfg!(unix) => File::open(folder)?.sync_all(),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::io::Write;
    use std::process::Command;

    use spwk_testkit::api::FileServiceFixture;
    use spwk_testkit::api::TestFolder;
    use spwk_testkit::api::check_file_service;

    use super::*;

    /// Tells the child process of the crash test which file to save.
    const CRASH_FILE: &str = "SPWK_TEST_CRASH_FILE";

    /// The native service in a folder of its own.
    struct Fixture(TestFolder);

    impl FileServiceFixture for Fixture {
        fn service(&self) -> &dyn FileService {
            &NativeFileService
        }

        fn location(&self, name: &str) -> FileLocation {
            self.0.location(name)
        }

        fn file_count(&self) -> usize {
            self.0.names().unwrap().len()
        }
    }

    #[test]
    fn meets_the_contract_of_the_file_service() {
        assert_eq!(check_file_service(|| Fixture(TestFolder::new())), Ok(()));
    }

    #[test]
    fn a_file_is_known_under_another_spelling_of_its_path() {
        let folder = TestFolder::new();
        let file = folder.location("Project.spwk");
        fs::write(file.as_path(), "old").unwrap();
        fs::create_dir(folder.location("more").as_path()).unwrap();
        let detour = folder.location("more").join("..").join("Project.spwk");
        assert!(NativeFileService.is_same_file(&file, &detour));
    }

    #[test]
    fn a_crash_while_saving_leaves_the_old_file_intact() {
        if let Some(path) = env::var_os(CRASH_FILE) {
            let file = FileLocation::new(path.into());
            let crash = &mut |out: &mut dyn Write| {
                out.write_all(b"half")?;
                out.flush()?;
                process::abort()
            };
            NativeFileService.save(&file, crash).unwrap();
        }
        let folder = TestFolder::new();
        let file = folder.location("Project.spwk");
        fs::write(file.as_path(), "old").unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .arg("a_crash_while_saving_leaves_the_old_file_intact")
            .env(CRASH_FILE, file.as_path())
            .status()
            .unwrap();
        assert!(!status.success(), "the child process has to crash");
        assert_eq!(fs::read_to_string(file.as_path()).unwrap(), "old");
    }

    #[test]
    fn a_protected_file_is_never_replaced() {
        let folder = TestFolder::new();
        let file = folder.location("Project.spwk");
        fs::write(file.as_path(), "old").unwrap();
        let open = fs::metadata(file.as_path()).unwrap().permissions();
        let mut protected = open.clone();
        protected.set_readonly(true);
        fs::set_permissions(file.as_path(), protected).unwrap();
        let result = NativeFileService.save(&file, &mut |out| out.write_all(b"new"));
        assert_eq!(result, Err(FileError::Denied));
        assert_eq!(fs::read_to_string(file.as_path()).unwrap(), "old");
        fs::set_permissions(file.as_path(), open).unwrap();
    }
}
