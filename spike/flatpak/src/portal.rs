// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The file-chooser portal and the document portal behind it.

use std::path::{Component, Path, PathBuf};

use ashpd::desktop::file_chooser::{FileFilter, SelectedFiles};
use ashpd::documents::{DocumentID, Documents};
use ashpd::zbus::block_on;

use crate::failure::Failure;
use crate::log::Log;

/// What the file chooser lets the user pick.
#[derive(Clone, Copy)]
pub enum Pick {
    /// One Project file, filtered to `*.spwk`.
    ProjectFile,
    /// One folder.
    Folder,
    /// One or more folders.
    Folders,
}

/// Opens the file chooser, in `folder` if given, and returns the paths the app gets for the
/// chosen files or folders.
///
/// # Errors
///
/// [`Failure::Portal`] if the portal call fails or the user cancels.
pub fn open(
    log: &Log,
    title: &str,
    pick: Pick,
    folder: Option<&Path>,
) -> Result<Vec<PathBuf>, Failure> {
    let (directory, multiple) = match pick {
        Pick::ProjectFile => (false, false),
        Pick::Folder => (true, false),
        Pick::Folders => (true, true),
    };
    log.line(format!(
        "OpenFile: title={title:?} directory={directory} multiple={multiple} \
         current_folder={folder:?}"
    ));
    let files = block_on(async {
        let mut request = SelectedFiles::open_file()
            .title(title)
            .modal(true)
            .directory(directory)
            .multiple(multiple)
            .current_folder::<&Path>(folder)?;
        if let Pick::ProjectFile = pick {
            request = request.filter(FileFilter::new("Spurwerk Project").glob("*.spwk"));
        }
        request.send().await?.response()
    })?;
    paths_of(log, &files)
}

/// Opens the save dialog with `name` proposed and returns the path the app gets.
///
/// # Errors
///
/// [`Failure::Portal`] if the portal call fails or the user cancels, [`Failure::Usage`] if the
/// portal returns no file.
pub fn save_as(log: &Log, name: &str) -> Result<PathBuf, Failure> {
    log.line(format!("SaveFile: current_name={name:?}"));
    let files = block_on(async {
        SelectedFiles::save_file()
            .title("Save Project as")
            .modal(true)
            .current_name(name)
            .filter(FileFilter::new("Spurwerk Project").glob("*.spwk"))
            .send()
            .await?
            .response()
    })?;
    paths_of(log, &files)?
        .into_iter()
        .next()
        .ok_or(Failure::Usage("the portal returned no file"))
}

fn paths_of(log: &Log, files: &SelectedFiles) -> Result<Vec<PathBuf>, Failure> {
    let mut paths = Vec::new();
    for uri in files.uris() {
        log.line(format!("  uri: {}", uri.as_str()));
        let path = path_of_uri(uri.as_str())
            .ok_or(Failure::Usage("the portal returned a URI that is not file://"))?;
        report_host_path(log, &path);
        paths.push(path);
    }
    if !files.choices().is_empty() {
        log.line(format!("  choices: {:?}", files.choices()));
    }
    Ok(paths)
}

/// Decodes a `file://` URI into a path; percent escapes are decoded byte by byte.
fn path_of_uri(uri: &str) -> Option<PathBuf> {
    let encoded = uri.strip_prefix("file://")?.as_bytes();
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut i = 0;
    while i < encoded.len() {
        let hex = encoded
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (encoded[i], hex) {
            (b'%', Some(byte)) => {
                bytes.push(byte);
                i += 3;
            }
            (byte, _) => {
                bytes.push(byte);
                i += 1;
            }
        }
    }
    Some(PathBuf::from(String::from_utf8_lossy(&bytes).into_owned()))
}

/// Logs the document id of a path below the document portal's mount point and the host path the
/// portal reports for it, or that the path is not a document.
pub fn report_host_path(log: &Log, path: &Path) {
    let result = block_on(async {
        let documents = Documents::new().await?;
        let mount = documents.mount_point().await?;
        let id = path
            .strip_prefix(mount.as_ref())
            .ok()
            .and_then(|rest| rest.components().next())
            .and_then(|first| match first {
                Component::Normal(name) => name.to_str().map(DocumentID::from),
                _ => None,
            });
        let Some(id) = id else {
            return Ok::<_, ashpd::Error>(format!(
                "not below the document mount point {}",
                mount.as_ref().display()
            ));
        };
        let hosts = documents.host_paths(&[id.clone()]).await?;
        Ok(match hosts.get(&id) {
            Some(host) => format!("document {id}, host path {}", host.as_ref().display()),
            None => format!("document {id}, no host path reported"),
        })
    });
    match result {
        Ok(text) => log.line(format!("  {}: {text}", path.display())),
        Err(e) => log.line(format!("  {}: document portal error: {e}", path.display())),
    }
}
