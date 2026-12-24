// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Handing a file or a page of the web to the program that the user has for it.

use std::fmt::Debug;

use spwk_shared_kernel::api::WebAddress;

use crate::file::FileLocation;

/// Opens files and pages of the web with their default program.
///
/// Both ways return once the platform took the file or the page over or refused, which can last as
/// long as the other program runs.
pub trait Opener: Debug + Send + Sync {
    /// Opens `file`.
    ///
    /// # Errors
    ///
    /// Returns [`OpenError`] when the file is missing or no program took it.
    fn open_file(&self, file: &FileLocation) -> Result<(), OpenError>;

    /// Opens `page` in the web browser, which then connects to its server.
    ///
    /// # Errors
    ///
    /// Returns [`OpenError`] when no program took it.
    fn open_page(&self, page: &WebAddress) -> Result<(), OpenError>;
}

/// Why nothing was opened; it names no path and no address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OpenError {
    /// There is no such file.
    #[error("the file does not exist")]
    NotFound,
    /// The platform has no program for it, or the program failed.
    #[error("no program opened it")]
    NotOpened,
}
