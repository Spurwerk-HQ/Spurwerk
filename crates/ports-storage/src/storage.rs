// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The storage port.

use std::fmt::Debug;

use crate::error::ReadError;
use crate::error::WriteError;
use crate::opened::Opened;

/// Turns a scope into the bytes of its file and back.
///
/// The bytes go to the disk through the file service. One value belongs to one file and may keep
/// what the next write can use again.
pub trait Storage: Debug + Send {
    /// What the file holds.
    type Scope;

    /// The size in bytes of the largest file that [`read`](Self::read) takes.
    fn size_limit(&self) -> u64;

    /// Reads a file that anyone may have written.
    ///
    /// # Errors
    ///
    /// The error says why the file is not opened.
    fn read(&mut self, file: &[u8]) -> Result<Opened<Self::Scope>, ReadError>;

    /// The file for `scope`. The same scope gives the same bytes, and [`read`](Self::read) takes
    /// them.
    ///
    /// # Errors
    ///
    /// The error says why there is no such file.
    fn write(&mut self, scope: &Self::Scope) -> Result<Vec<u8>, WriteError>;
}
