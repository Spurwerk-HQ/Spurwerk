// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much a language pack may hold, since it can come from anyone.

/// The largest number of bytes in one file of a language pack.
pub const MAX_FILE_BYTES: usize = 512 * 1024;

/// The largest number of files with messages in a language pack.
pub const MAX_CATALOGUE_FILES: usize = 64;

/// The largest number of messages and terms in a language pack.
pub(crate) const MAX_MESSAGES: usize = 20_000;

/// The largest number of bytes that a message takes in its file.
pub(crate) const MAX_MESSAGE_BYTES: usize = 8 * 1024;

/// The largest number of bytes in the text that comes out of a message.
pub(crate) const MAX_TEXT_BYTES: usize = 64 * 1024;

/// How deep placeables and calls may lie in each other.
pub(crate) const MAX_DEPTH: usize = 16;

/// The largest number of characters in a name of a language.
pub(crate) const MAX_NAME_CHARS: usize = 64;

/// The largest number of characters in a separator or a date pattern.
pub(crate) const MAX_FORMAT_CHARS: usize = 32;

/// The largest number of fallback languages.
pub(crate) const MAX_FALLBACKS: usize = 8;
