// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a pack is made of.

use std::ffi::OsStr;
use std::path::Path;

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_storage::api::MAX_ENTRY_NAME;
use spwk_ports_storage::api::is_portable;
use spwk_shared_kernel::api::is_plain_line;

use crate::error::PackProblem;

/// Which files belong to one kind of pack.
#[derive(Clone, Copy, Debug)]
pub struct PackShape {
    /// The name of the file that every pack has.
    pub manifest: &'static str,
    /// The endings of the files that belong to a pack, without the dot, each with the largest size
    /// of such a file. The template licences share the `txt` limit. Others are left alone.
    pub endings: &'static [(&'static str, ByteLimit)],
    /// The largest number of files.
    pub files: usize,
    /// The largest size of all files together.
    pub size: ByteLimit,
    /// Groups of endings, each with the largest size of such files in all packs of a folder.
    pub sums: &'static [(&'static [&'static str], ByteLimit)],
}

impl PackShape {
    /// The largest size of the file called `name`, or `None` if it does not belong to a pack.
    pub(crate) fn size_of(&self, name: &str) -> Option<ByteLimit> {
        let ending = ending(name)?;
        let known = self.endings.iter().find(|(known, _)| *known == ending);
        known.map(|(_, size)| *size)
    }
}

/// The ending of the file called `name` without the dot.
pub(crate) fn ending(name: &str) -> Option<&str> {
    match name {
        "LICENSE-MIT" | "LICENSE-APACHE" => Some("txt"),
        _ => Path::new(name).extension().and_then(OsStr::to_str),
    }
}

/// Whether a file or folder of a pack can be called `name`: on every platform, and shown as it is.
pub(crate) fn is_file_name(name: &str) -> bool {
    is_portable(name) && is_plain_line(name, MAX_ENTRY_NAME)
}

/// The files of a pack in the folder or archive that it lies in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackContent {
    /// The name of the folder.
    pub name: String,
    /// The files in the order of their names.
    pub files: Vec<PackFile>,
}

/// One file of a pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackFile {
    /// The name of the file.
    pub name: String,
    /// What it holds.
    pub content: Vec<u8>,
}

impl PackFile {
    /// What the file holds as text.
    ///
    /// # Errors
    ///
    /// Returns [`PackProblem::NoText`] when it is no text in UTF-8.
    pub fn text(&self) -> Result<&str, PackProblem> {
        str::from_utf8(&self.content).map_err(PackProblem::NoText)
    }
}
