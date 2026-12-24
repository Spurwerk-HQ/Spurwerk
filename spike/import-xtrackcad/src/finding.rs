// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use thiserror::Error;

use crate::error::RecordProblem;

/// Something the import could not take over as it stands, for the preview.
#[derive(Clone, Debug, Error, PartialEq)]
#[error("line {line}: {reason}")]
pub struct Finding {
    /// The line in the layout file, counted from 1; 0 for the file as a whole.
    pub line: usize,
    /// What it is.
    pub reason: FindingReason,
}

/// What the import could not take over.
#[derive(Clone, Debug, Error, PartialEq)]
#[non_exhaustive]
pub enum FindingReason {
    /// The file ends without its closing record, so objects may be missing.
    #[error("the file is cut off")]
    CutOff,
    /// The object is damaged and left out.
    #[error("left out: {0}")]
    Damaged(RecordProblem),
    /// The importer does not take this kind of record over.
    #[error("left out: records of the kind {0} are not imported")]
    NotImported(String),
    /// The scale table does not know the scale, so the gauge is missing.
    #[error("the scale {0} is unknown")]
    UnknownScale(String),
    /// The object it names as its neighbour does not exist or does not name it in return.
    #[error("end {end} names the object {neighbour}, which is not joined to it")]
    LooseEnd {
        /// The number of the end.
        end: usize,
        /// The index of the neighbour in the file.
        neighbour: u32,
    },
    /// Two joined ends lie apart.
    #[error("end {end} lies {gap_mm:.2} mm from the end it is joined to")]
    Gap {
        /// The number of the end.
        end: usize,
        /// The distance.
        gap_mm: f64,
    },
    /// The stretches of a path do not touch, or it starts at no end of its piece; it is left out.
    #[error("the path {0} is broken")]
    BrokenPath(String),
    /// A note leads to a file on its author's computer, which only the user can attach.
    #[error("the document {0} has to be attached again")]
    DocumentToAttach(String),
    /// The piece has ends but no path.
    #[error("the piece has no path")]
    NoPath,
}
