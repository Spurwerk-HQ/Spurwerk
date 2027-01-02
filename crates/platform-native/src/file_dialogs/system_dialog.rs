// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs of Windows and macOS.

use std::path::PathBuf;

use raw_window_handle::HasDisplayHandle;
use raw_window_handle::HasWindowHandle;
#[cfg(target_os = "macos")]
use rfd::AsyncFileDialog as PlatformDialog;
#[cfg(windows)]
use rfd::FileDialog as PlatformDialog;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;

use crate::file_offer::FileOffer;

/// A dialog without content that belongs to a window.
#[derive(Clone, Debug)]
pub(super) struct SystemDialog {
    empty: PlatformDialog,
}

impl SystemDialog {
    pub(super) fn new(window: &(impl HasWindowHandle + HasDisplayHandle)) -> Self {
        Self {
            empty: PlatformDialog::new().set_parent(window),
        }
    }

    /// Asks for a path, or says why there is none. The platform does not tell a dialog that could
    /// not be shown apart from one that the user cancelled.
    pub(super) fn show(
        &self,
        question: &FileQuestion,
        offer: &FileOffer,
    ) -> Result<PathBuf, FileAnswer> {
        let mut dialog = self.empty.clone().set_title(&question.title);
        if let Some(kind) = question.purpose.kind()
            && !kind.extensions.is_empty()
        {
            dialog = dialog.add_filter(&kind.name, &kind.extensions);
        }
        if let Some(folder) = &offer.folder {
            dialog = dialog.set_directory(folder);
        }
        if let Some(name) = &offer.name {
            dialog = dialog.set_file_name(name);
        }
        wait_for(dialog, &question.purpose).ok_or(FileAnswer::Cancelled)
    }
}

#[cfg(windows)]
fn wait_for(dialog: PlatformDialog, purpose: &FilePurpose) -> Option<PathBuf> {
    match purpose {
        FilePurpose::Open(_) => dialog.pick_file(),
        FilePurpose::Save { .. } => dialog.save_file(),
        FilePurpose::Folder | FilePurpose::NewFolder { .. } => dialog.pick_folder(),
    }
}

/// The panel is a sheet of the window, whose thread goes on meanwhile.
#[cfg(target_os = "macos")]
fn wait_for(dialog: PlatformDialog, purpose: &FilePurpose) -> Option<PathBuf> {
    use crate::block_on::block_on;

    let file = match purpose {
        FilePurpose::Open(_) => block_on(dialog.pick_file()),
        FilePurpose::Save { .. } => block_on(dialog.save_file()),
        FilePurpose::Folder | FilePurpose::NewFolder { .. } => block_on(dialog.pick_folder()),
    };
    file.map(|file| file.path().to_owned())
}
