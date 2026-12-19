// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! File operations the app needs on paths the portal gave it: atomic save, backups with a kept
//! count, and a read-only walk of another tool's installation.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::failure::Failure;
use crate::log::Log;

/// Deepest folder level the import walk enters.
const WALK_MAX_DEPTH: usize = 8;
/// Most entries the import walk visits.
const WALK_MAX_ENTRIES: usize = 20_000;
/// Bytes of a file shown in the log.
const PREVIEW_BYTES: usize = 80;
/// Name prefix of the spike's backup files.
const BACKUP_PREFIX: &str = "spike-backup-";

fn unix_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default()
}

/// Text of a stand-in Project file, marked with the command that wrote it and the time.
pub fn project_content(written_by: &str) -> Vec<u8> {
    format!(
        "spwk-spike-flatpak project\nwritten by {written_by} at {} ms\n",
        unix_millis()
    )
    .into_bytes()
}

/// Writes `bytes` to `target` atomically: a temporary file in the same folder, flushed to disk,
/// renamed over the target, then the folder flushed. Every step is logged.
///
/// # Errors
///
/// [`Failure::Io`] naming the step that failed; the temporary file is removed then.
pub fn atomic_write(log: &Log, target: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let folder = target.parent().unwrap_or(Path::new("."));
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temp = folder.join(format!(".{name}.spike-tmp-{}", std::process::id()));
    log.line(format!("atomic write {} via {}", target.display(), temp.display()));
    let result = write_temp(&temp, bytes).and_then(|()| {
        fs::rename(&temp, target).map_err(|e| Failure::Io("rename over the target", e))
    });
    match &result {
        Ok(()) => {
            log.line("  temp written, synced and renamed over the target");
            match File::open(folder).and_then(|dir| dir.sync_all()) {
                Ok(()) => log.line("  folder synced"),
                Err(e) => log.line(format!("  folder sync failed: {e} (kind {:?})", e.kind())),
            }
        }
        Err(failure) => {
            log.line(format!("  failed: {failure}"));
            match fs::remove_file(&temp) {
                Ok(()) => log.line("  temp removed"),
                Err(e) => log.line(format!("  temp not removed: {e}")),
            }
        }
    }
    result
}

fn write_temp(temp: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let mut file = File::create(temp).map_err(|e| Failure::Io("create the temp file", e))?;
    file.write_all(bytes)
        .map_err(|e| Failure::Io("write the temp file", e))?;
    file.sync_all()
        .map_err(|e| Failure::Io("sync the temp file", e))
}

/// Logs the size of `path` and the start of its content, or why it cannot be read.
pub fn report_read(log: &Log, path: &Path) {
    let mut preview = vec![0; PREVIEW_BYTES];
    let read = File::open(path).and_then(|mut f| {
        let len = f.metadata()?.len();
        let n = f.read(&mut preview)?;
        Ok((len, n))
    });
    match read {
        Ok((len, n)) => log.line(format!(
            "  read {}: {len} bytes, starts {:?}",
            path.display(),
            String::from_utf8_lossy(&preview[..n])
        )),
        Err(e) => log.line(format!(
            "  read {} failed: {e} (kind {:?})",
            path.display(),
            e.kind()
        )),
    }
}

/// Logs the names in a folder, or why it cannot be listed.
pub fn report_listing(log: &Log, folder: &Path) {
    match sorted_names(folder) {
        Ok(names) => log.line(format!(
            "  listing {}: {} entries {names:?}",
            folder.display(),
            names.len()
        )),
        Err(e) => log.line(format!(
            "  listing {} failed: {e} (kind {:?})",
            folder.display(),
            e.kind()
        )),
    }
}

fn sorted_names(folder: &Path) -> std::io::Result<Vec<String>> {
    let mut names = fs::read_dir(folder)?
        .map(|entry| entry.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<std::io::Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

/// Writes one backup into `folder` atomically and deletes the oldest of the spike's backups
/// there until `kept` remain.
///
/// # Errors
///
/// [`Failure::Io`] if the backup cannot be written or the folder cannot be listed.
pub fn backup(log: &Log, folder: &Path, kept: usize) -> Result<(), Failure> {
    let target = folder.join(format!("{BACKUP_PREFIX}{}.zip", unix_millis()));
    atomic_write(log, &target, b"stand-in for a backup archive\n")?;
    let backups: Vec<String> = sorted_names(folder)
        .map_err(|e| Failure::Io("list the backup folder", e))?
        .into_iter()
        .filter(|n| n.starts_with(BACKUP_PREFIX))
        .collect();
    let excess = backups.len().saturating_sub(kept);
    for name in backups.iter().take(excess) {
        match fs::remove_file(folder.join(name)) {
            Ok(()) => log.line(format!("  deleted old backup {name}")),
            Err(e) => log.line(format!(
                "  delete of {name} failed: {e} (kind {:?})",
                e.kind()
            )),
        }
    }
    report_listing(log, folder);
    Ok(())
}

/// Walks `folder` read-only within fixed limits, logs counts and the start of the first file,
/// then tries to create and remove a probe file to show whether the folder is writable.
pub fn import_walk(log: &Log, folder: &Path) {
    log.line(format!("import walk {}", folder.display()));
    let mut stack: Vec<(PathBuf, usize)> = vec![(folder.to_path_buf(), 0)];
    let (mut dirs, mut files, mut bytes, mut errors, mut visited) = (0, 0, 0u64, 0, 0);
    let mut first_file: Option<PathBuf> = None;
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            errors += 1;
            continue;
        };
        dirs += 1;
        for entry in entries {
            visited += 1;
            if visited > WALK_MAX_ENTRIES {
                break;
            }
            let Ok(entry) = entry else {
                errors += 1;
                continue;
            };
            match entry.metadata() {
                Ok(meta) if meta.is_dir() && depth < WALK_MAX_DEPTH => {
                    stack.push((entry.path(), depth + 1));
                }
                Ok(meta) if meta.is_file() => {
                    files += 1;
                    bytes += meta.len();
                    if first_file.is_none() {
                        first_file = Some(entry.path());
                    }
                }
                Ok(_) => {}
                Err(_) => errors += 1,
            }
        }
    }
    log.line(format!(
        "  {dirs} folders, {files} files, {bytes} bytes, {errors} errors, {visited} entries"
    ));
    if let Some(file) = first_file {
        report_read(log, &file);
    }
    let probe = folder.join(".spike-write-probe");
    match File::create(&probe) {
        Ok(_) => {
            log.line("  write probe: created, so the folder is writable");
            let _ = fs::remove_file(&probe);
        }
        Err(e) => log.line(format!(
            "  write probe: refused: {e} (kind {:?})",
            e.kind()
        )),
    }
}
