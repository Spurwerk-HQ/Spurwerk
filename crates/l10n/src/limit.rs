// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much a language pack may hold, since it can come from anyone.

/// The largest number of bytes in one file of a language pack.
pub const MAX_FILE_BYTES: usize = flieder_i18n::sources::FILE_BYTES;

/// The largest number of files with messages in a language pack.
pub const MAX_CATALOGUE_FILES: usize = flieder_i18n::sources::FILES;

/// The largest number of messages and terms in a language pack.
pub(crate) const MAX_MESSAGES: usize = flieder_i18n::sources::ENTRIES;

/// The largest number of bytes that a message takes in its file.
pub(crate) const MAX_MESSAGE_BYTES: usize = flieder_i18n::sources::ENTRY_BYTES;

/// The largest number of bytes that a message takes together with everything it refers to, which
/// counts at every reference.
pub(crate) const MAX_EXPANDED_BYTES: usize = flieder_i18n::sources::EXPANDED_BYTES;

/// How deep placeables and calls may lie in each other.
pub(crate) const MAX_DEPTH: usize = flieder_i18n::sources::DEPTH;

/// The largest number of characters in a name, a tag or the version of a language.
pub(crate) const MAX_NAME_CHARS: usize = 64;

/// The largest number of characters in the licence.
pub(crate) const MAX_LICENCE_CHARS: usize = 256;

/// The largest number of characters in a date pattern.
pub(crate) const MAX_DATE_CHARS: usize = 32;

/// The largest number of characters that a message quotes from the parser of a file.
pub(crate) const MAX_QUOTED_CHARS: usize = 256;

/// The largest number of fallback languages.
pub(crate) const MAX_FALLBACKS: usize = flieder_i18n::sources::FALLBACKS;

/// The largest number of problems, and of notes, that a look at a pack lists.
pub(crate) const MAX_PROBLEMS: usize = 1000;
