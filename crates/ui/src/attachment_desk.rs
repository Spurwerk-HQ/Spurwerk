// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window learns about files that are to belong to notes.

/// Why a file was not attached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachFailure {
    /// There is no such file.
    Missing,
    /// The file is protected.
    Denied,
    /// The file is larger than an attached file can be.
    TooLarge,
    /// There is nothing in the file.
    Empty,
    /// The file is an image that is damaged or has a form that is not known.
    Image,
    /// The file is an image with too many pixels.
    TooManyPixels,
    /// The platform cannot read the file.
    Unreadable,
}
