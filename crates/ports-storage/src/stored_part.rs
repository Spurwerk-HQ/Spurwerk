// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a store gives to a backup.

use spwk_ports_platform::api::FileLocation;

/// A part of the data root that a backup takes in and a restore replaces as a whole.
///
/// It is a folder with the files of one store. A store joins the backup by handing one out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredPart {
    /// The name of the part in the backup, which never changes.
    pub id: &'static str,
    /// The version of what the files hold. A restore refuses files of a newer one.
    pub schema_version: u32,
    /// Where the files are.
    pub folder: FileLocation,
}
