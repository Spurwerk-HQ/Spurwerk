// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The first steps that both programs share.

use spwk_data_root::api::DataRoot;
use spwk_data_root::api::ProgramVersion;
use spwk_platform_native::api::NativeFileService;

use crate::command_line::CommandLine;
use crate::start_error;

const VERSION: ProgramVersion = ProgramVersion::new(env!("CARGO_PKG_VERSION"));

/// Finds and opens the data root, which stays locked for this process as long as the value lives.
pub(crate) fn open_data_root(options: &CommandLine) -> anyhow::Result<DataRoot> {
    let place = spwk_platform_native::api::locate_data_root(options.data_root.as_deref())?;
    let data_root = DataRoot::open(&NativeFileService, &place.folder, VERSION)?;
    if let Some(replaced) = &place.replaced {
        let recorded = spwk_data_root::api::record_override(
            &NativeFileService,
            replaced,
            &place.folder,
            VERSION,
        );
        // Without its entry the folder still works; only a later removal cannot offer it.
        if let Err(error) = recorded {
            start_error::tell(&error.into());
        }
    }
    Ok(data_root)
}
