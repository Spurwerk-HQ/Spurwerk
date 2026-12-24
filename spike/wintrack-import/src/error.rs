// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use thiserror::Error;

/// Why a file is not a plan this importer can read. Offsets count bytes from the file start.
#[derive(Clone, Copy, Debug, Error, PartialEq)]
#[non_exhaustive]
pub enum ParseError {
    /// The file exceeds the size limit.
    #[error("the file has {size} bytes, more than the limit of {limit}")]
    TooLarge {
        /// Size of the file.
        size: usize,
        /// Largest size that is read.
        limit: usize,
    },
    /// The file ends inside a field.
    #[error("the file ends inside the field at offset {offset}")]
    UnexpectedEnd {
        /// Start of the incomplete field.
        offset: usize,
    },
    /// The preview header does not describe a preview of this format.
    #[error("the file does not start with a plan preview")]
    UnsupportedPreview,
    /// The object list does not start with the known format marker and class.
    #[error("no known object list at offset {offset}")]
    UnsupportedObjectList {
        /// Start of the object list.
        offset: usize,
    },
    /// The object list announces more objects than the format can hold.
    #[error("the plan announces {count} objects, more than the format allows")]
    TooManyObjects {
        /// Announced number of objects.
        count: u16,
    },
    /// An object refers to a layer, connection or endpoint that does not exist.
    #[error("object {object} refers to a layer, object or endpoint that does not exist")]
    InvalidReference {
        /// One-based number of the object.
        object: u16,
    },
    /// A layer is neither visible nor hidden.
    #[error("the layer at offset {offset} is malformed")]
    InvalidLayer {
        /// Start of the layer entry.
        offset: usize,
    },
    /// A coordinate or length is infinite or not a number.
    #[error("the number at offset {offset} is not finite")]
    NonFiniteNumber {
        /// Start of the number.
        offset: usize,
    },
    /// A text uses the wide-character form, which no known plan contains.
    #[error("the text at offset {offset} uses an unsupported encoding")]
    UnsupportedText {
        /// Start of the text.
        offset: usize,
    },
    /// The trailer does not point to the article definitions.
    #[error("the trailer at offset {offset} is not that of a known plan")]
    UnsupportedTrailer {
        /// Start of the trailer.
        offset: usize,
    },
}
