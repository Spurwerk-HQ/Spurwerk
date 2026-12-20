// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! O-90: whether the app can make a document-portal entry lasting from inside the sandbox.
//!
//! Each recorded Project is passed back to the document portal with `Add`, `AddFull` and
//! `AddNamed`, each asking for a persistent entry; every answer is logged.

use std::fs::{File, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use ashpd::documents::{DocumentFlags, Documents};
use ashpd::zbus::block_on;

use crate::log::Log;
use crate::portal;

/// `O_PATH` on Linux x86-64 and arm64; the document portal accepts only such descriptors.
const O_PATH: i32 = 0o10_000_000;

fn open_path(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().read(true).custom_flags(O_PATH).open(path)
}

/// Asks the document portal for a persistent entry of `path` in every way open to a sandboxed
/// app and logs each answer next to the document id the path had before.
pub fn try_all(log: &Log, path: &Path) {
    log.line(format!("persist {}", path.display()));
    portal::report_host_path(log, path);
    let file = match open_path(path) {
        Ok(file) => file,
        Err(e) => {
            log.line(format!("  open O_PATH failed: {e} (kind {:?})", e.kind()));
            return;
        }
    };
    let result = block_on(async {
        let documents = Documents::new().await?;
        let answer = |name: &str, r: Result<String, ashpd::Error>| match r {
            Ok(text) => log.line(format!("  {name}: {text}")),
            Err(e) => log.line(format!("  {name}: refused: {e}")),
        };
        answer(
            "Add(reuse_existing, persistent)",
            documents.add(&file, true, true).await.map(|id| format!("id {id}")),
        );
        answer(
            "Add(unique, persistent)",
            documents.add(&file, false, true).await.map(|id| format!("id {id}")),
        );
        answer(
            "AddFull(REUSE_EXISTING | PERSISTENT)",
            documents
                .add_full(
                    &[&file],
                    DocumentFlags::REUSE_EXISTING | DocumentFlags::PERSISTENT,
                    None,
                    &[],
                )
                .await
                .map(|(ids, _)| format!("ids {ids:?}")),
        );
        match (path.parent().map(open_path), path.file_name()) {
            (Some(Ok(parent)), Some(name)) => answer(
                "AddNamed(parent, name, reuse_existing, persistent)",
                documents
                    .add_named(&parent, name, true, true)
                    .await
                    .map(|id| format!("id {id}")),
            ),
            _ => log.line("  AddNamed: parent folder not openable"),
        }
        Ok::<_, ashpd::Error>(())
    });
    if let Err(e) = result {
        log.line(format!("  document portal error: {e}"));
    }
    portal::report_host_path(log, path);
}
