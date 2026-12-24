// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use thiserror::Error;
use zip::result::ZipError;

/// Why a file cannot be imported at all.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ImportError {
    /// The file has no `VERSION` record.
    #[error("the file is not an XTrackCAD layout")]
    NotALayout,
    /// The first record of the file is not `CONTENTS`.
    #[error("the file is not an XTrackCAD parameter file")]
    NotALibrary,
    /// The file states a format version this importer does not know.
    #[error("format version {0} is not supported")]
    UnsupportedVersion(u32),
    /// A record of the file header is damaged.
    #[error("the file header is damaged")]
    Header(#[from] RecordError),
    /// The file or a part of it is larger than a limit allows.
    #[error("the file exceeds the limit for {0}")]
    LimitExceeded(&'static str),
    /// The archive cannot be read.
    #[error("the archive cannot be read")]
    Archive(#[from] ZipError),
    /// An entry of the archive cannot be decompressed.
    #[error("the layout in the archive cannot be decompressed")]
    ArchiveEntry(#[source] std::io::Error),
    /// The archive holds no layout, or more than one.
    #[error("the archive holds {0} layouts instead of one")]
    ArchiveLayouts(usize),
}

/// A record that does not follow the format.
#[derive(Clone, Debug, Error, PartialEq)]
#[error("line {line}: {problem}")]
pub struct RecordError {
    /// The line in the layout file, counted from 1.
    pub line: usize,
    /// What is wrong with it.
    pub problem: RecordProblem,
}

/// What is wrong with a record.
#[derive(Clone, Copy, Debug, Error, PartialEq)]
#[non_exhaustive]
pub enum RecordProblem {
    /// The record ends before this field.
    #[error("the field `{0}` is missing")]
    Missing(&'static str),
    /// The field is no number, or one outside the accepted range.
    #[error("the field `{0}` is not a valid number")]
    Number(&'static str),
    /// A quoted text has no closing quote, or more text directly after it.
    #[error("a quoted text is not closed properly")]
    Quote,
    /// The object has fewer endpoints than its kind needs.
    #[error("the object lacks endpoints")]
    Endpoints,
    /// The object has no usable curve.
    #[error("the object lacks its geometry")]
    Geometry,
}
