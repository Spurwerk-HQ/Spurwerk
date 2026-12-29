// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading a pack from a ZIP archive that anyone could have made.

use std::collections::BTreeSet;
use std::io::Cursor;
use std::io::Read;
use std::io::Seek;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_storage::api::MAX_ARCHIVE_BYTES;
use spwk_ports_storage::api::MAX_ARCHIVE_ENTRIES;
use spwk_ports_storage::api::is_entry_name;
use zip::CompressionMethod;
use zip::ZipArchive;
use zip::read::ZipFile;

use crate::error::PackProblem;
use crate::pack::PackContent;
use crate::pack::PackFile;
use crate::pack::PackShape;

/// The largest archive that is read.
pub const MAX_ARCHIVE_SIZE: ByteLimit = ByteLimit::new(MAX_ARCHIVE_BYTES as u64);

/// Reads the pack in `archive`, whose files lie in it directly or in its only folder. What lies
/// deeper or beside that folder is left alone.
///
/// # Errors
///
/// Returns [`PackProblem`] when the archive cannot be read, breaks a rule for names or a limit, or
/// holds no pack.
pub fn unpack(archive: &[u8], shape: &PackShape) -> Result<PackContent, PackProblem> {
    if archive.len() > MAX_ARCHIVE_BYTES {
        return Err(FileError::TooLarge.into());
    }
    let mut archive = ZipArchive::new(Cursor::new(archive))?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(PackProblem::TooManyFiles);
    }
    let names = names(&mut archive)?;
    let folder = folder_of_pack(&names, shape)?;
    let mut files = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let name = name
            .strip_prefix(&folder)
            .filter(|name| !name.contains('/'));
        let Some((name, size)) = name.and_then(|name| Some((name, shape.size_of(name)?))) else {
            continue;
        };
        if files.len() == shape.files {
            return Err(PackProblem::TooManyFiles);
        }
        files.push(PackFile {
            name: name.to_owned(),
            content: content(archive.by_index(index)?, size)?,
        });
    }
    files.sort_unstable_by(|one, other| one.name.cmp(&other.name));
    Ok(PackContent {
        name: folder.trim_end_matches('/').to_owned(),
        files,
    })
}

/// The names of all entries, those of folders with a slash at their end.
fn names(archive: &mut ZipArchive<impl Read + Seek>) -> Result<Vec<String>, PackProblem> {
    let mut seen = BTreeSet::new();
    let mut names = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let entry = archive.by_index_raw(index)?;
        let name = entry.name()?.into_owned();
        // On Windows and macOS, `A` and `a` are the same file.
        let is_new = seen.insert(name.to_lowercase());
        let is_allowed = is_entry_name(name.strip_suffix('/').unwrap_or(&name));
        if !is_allowed || !is_new || entry.is_symlink() {
            return Err(PackProblem::ForbiddenName);
        }
        names.push(name);
    }
    Ok(names)
}

/// The folder with the manifest, with a slash at its end, or nothing if the archive itself holds it.
fn folder_of_pack(names: &[String], shape: &PackShape) -> Result<String, PackProblem> {
    let is_root =
        |folder: &&str| folder.is_empty() || folder.find('/') == folder.len().checked_sub(1);
    let folders = names
        .iter()
        .filter_map(|name| name.strip_suffix(shape.manifest));
    let mut folders: Vec<_> = folders.filter(is_root).collect();
    folders.sort_unstable();
    match folders.as_slice() {
        ["", ..] => Ok(String::new()),
        [folder] => Ok((*folder).to_owned()),
        _ => Err(PackProblem::NoManifest(shape.manifest)),
    }
}

/// What `file` holds if that is no larger than `size`, whatever the archive says about it.
fn content(file: ZipFile<'_, impl Read>, size: ByteLimit) -> Result<Vec<u8>, PackProblem> {
    let method = file.compression();
    let is_readable = matches!(
        method,
        CompressionMethod::Stored | CompressionMethod::Deflated
    );
    if file.encrypted() || !is_readable {
        return Err(PackProblem::NoArchive);
    }
    let mut content = Vec::new();
    let mut file = file.take(size.get().saturating_add(1));
    file.read_to_end(&mut content)
        .or(Err(PackProblem::NoArchive))?;
    if u64::try_from(content.len()).is_ok_and(|length| length <= size.get()) {
        Ok(content)
    } else {
        Err(FileError::TooLarge.into())
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::*;

    const SHAPE: PackShape = PackShape {
        manifest: "profile.theme.toml",
        endings: &[("toml", ByteLimit::new(100)), ("txt", ByteLimit::new(1000))],
        files: 3,
    };

    /// An archive of files with their names and contents; a name ending with a slash is a folder.
    fn archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in entries {
            if name.ends_with('/') {
                writer.add_directory(*name, options).unwrap();
            } else {
                writer.start_file(*name, options).unwrap();
                writer.write_all(content).unwrap();
            }
        }
        writer.finish().unwrap().into_inner()
    }

    fn read(entries: &[(&str, &[u8])]) -> Result<PackContent, PackProblem> {
        unpack(&archive(entries), &SHAPE)
    }

    fn names(pack: &PackContent) -> Vec<&str> {
        pack.files.iter().map(|file| file.name.as_str()).collect()
    }

    #[test]
    fn an_archive_keeps_the_template_licences() {
        let pack = read(&[
            ("night/profile.theme.toml", b"id"),
            ("night/LICENSE-APACHE", b"Apache"),
            ("night/LICENSE-MIT", b"MIT"),
            ("night/LICENSE-other", b"ignored"),
        ])
        .expect("the template fits the three-file limit");
        assert_eq!(
            names(&pack),
            ["LICENSE-APACHE", "LICENSE-MIT", "profile.theme.toml"]
        );
        assert_eq!(pack.files[0].text(), Ok("Apache"));
        assert_eq!(pack.files[1].text(), Ok("MIT"));
    }

    #[test]
    fn a_pack_lies_in_the_archive_or_in_its_only_folder() {
        let pack = read(&[
            ("profile.theme.toml", b"id"),
            ("LICENSE.txt", b"MIT"),
            ("picture.png", b"x"),
            ("deeper/profile.theme.toml", b"another"),
        ])
        .unwrap();
        assert_eq!(
            (pack.name.as_str(), names(&pack)),
            ("", vec!["LICENSE.txt", "profile.theme.toml"])
        );
        assert_eq!(pack.files[1].text(), Ok("id"));

        let entries: [(&str, &[u8]); 4] = [
            ("night/", b""),
            ("night/profile.theme.toml", b"id"),
            ("night/colours.toml", b""),
            ("__MACOSX/night.toml", b""),
        ];
        let pack = read(&entries).unwrap();
        assert_eq!(
            (pack.name.as_str(), names(&pack)),
            ("night", vec!["colours.toml", "profile.theme.toml"])
        );
    }

    #[test]
    fn an_archive_without_one_pack_is_refused() {
        let missing = Err(PackProblem::NoManifest("profile.theme.toml"));
        assert_eq!(read(&[("colours.toml", b"")]), missing);
        assert_eq!(read(&[("a/b/profile.theme.toml", b"")]), missing);
        assert_eq!(
            read(&[("a/profile.theme.toml", b""), ("b/profile.theme.toml", b"")]),
            missing
        );
        assert_eq!(read(&[("myprofile.theme.toml", b"")]), missing);
        assert_eq!(unpack(b"no archive", &SHAPE), Err(PackProblem::NoArchive));
        assert_eq!(unpack(b"", &SHAPE), Err(PackProblem::NoArchive));
    }

    #[test]
    fn names_that_lead_elsewhere_or_stand_twice_are_refused() {
        for name in [
            "../a.toml",
            "/a.toml",
            "C:/a.toml",
            "a\\b.toml",
            "a//b.toml",
            "PROFILE.THEME.toml",
        ] {
            let refused = read(&[("profile.theme.toml", b""), (name, b"")]);
            assert_eq!(refused, Err(PackProblem::ForbiddenName), "{name}");
        }
    }

    /// The sizes that an archive states are not trusted, since the content is counted.
    #[test]
    fn limits_hold_for_what_comes_out() {
        let bomb = vec![b' '; 100_000];
        let large = Err(PackProblem::File(FileError::TooLarge));
        assert_eq!(read(&[("profile.theme.toml", &bomb)]), large);
        for name in ["LICENSE-MIT", "LICENSE-APACHE"] {
            let entries: [(&str, &[u8]); 2] = [("profile.theme.toml", b"id"), (name, &bomb)];
            assert_eq!(read(&entries), large, "{name}");
        }
        let many: Vec<_> = ["profile.theme.toml", "a.toml", "b.toml", "c.toml"]
            .map(|name| (name, b"".as_slice()))
            .into();
        assert_eq!(read(&many), Err(PackProblem::TooManyFiles));
    }

    #[test]
    fn a_damaged_file_is_refused() {
        let mut archive = archive(&[("profile.theme.toml", b"schema = 2 and more")]);
        let content = 30 + "profile.theme.toml".len() + 4;
        archive[content] ^= 0x55;
        assert_eq!(unpack(&archive, &SHAPE), Err(PackProblem::NoArchive));
    }
}
