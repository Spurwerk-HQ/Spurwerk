// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads `XTrackCAD` layouts (`.xtc`, `.xtce`) into a plan and parameter files (`.xtp`) into
//! Catalogue entries, both in Spurwerk's terms.
//!
//! The work runs in two steps with a model each, so that either side can be replaced alone:
//! [`source`] holds a file as it states itself, in inches and compass angles, and [`convert`] and
//! [`convert_library`] turn it into an [`ImportPlan`] or a [`CatalogueImport`] in millimetres and
//! mathematical angles. [`match_articles`] then finds the articles of a plan among the entries.
//!
//! Nothing is changed or guessed silently: whatever cannot be taken over is a [`Finding`] with its
//! line in the file, and what is left out on purpose is counted as an [`Omission`].

mod archive;
mod catalogue;
mod convert;
mod error;
mod finding;
mod geometry;
mod limits;
mod matching;
mod omission;
mod plan;
mod scales;
pub mod source;
mod style;
mod summary;
mod text;
mod vehicle;

pub use catalogue::{
    CatalogueImport, EntryLabel, OutlineText, PierHeight, StructureEntry, TrackEntry, VehicleEntry,
};
pub use convert::{convert, convert_library};
pub use error::{ImportError, RecordError, RecordProblem};
pub use finding::{Finding, FindingReason};
pub use geometry::{Point, Segment};
pub use limits::Limits;
pub use matching::{ArticleMatch, match_articles};
pub use omission::{Omission, Omissions};
pub use plan::{
    ArticleRef, Attachment, Drawing, DrawingUse, End, EndRef, ImportPlan, Joint, Label,
    LayerSettings, PlanLayer, SleeperMeasures, Track, TrackKind, TrackLook, TrackPath, TrackSource,
    Turntable,
};
pub use scales::{Scale, ScaleTable};
pub use style::{Colour, LineType, LineWidth, Shape, ShapeStyle, TextStyle, Timber, TimberProfile};
pub use summary::ImportSummary;
pub use vehicle::{CalendarDate, OwnedVehicle, VehicleKind, VehicleModel};

#[cfg(test)]
use proptest as _;

/// Reads a layout file, plain or as an archive, into a plan.
///
/// # Errors
///
/// Fails when the bytes are no layout of a supported version or exceed `limits`. Damage to a single
/// object is a finding of the plan instead.
pub fn import_layout(
    bytes: &[u8],
    scales: &ScaleTable,
    limits: &Limits,
) -> Result<ImportPlan, ImportError> {
    let layout = if archive::is_archive(bytes) {
        source::Layout::parse(&archive::layout_bytes(bytes, limits)?, limits)?
    } else {
        source::Layout::parse(bytes, limits)?
    };
    Ok(convert(&layout, scales))
}

/// Reads a parameter file into Catalogue entries.
///
/// # Errors
///
/// Fails when the bytes are no parameter file or exceed `limits`. Damage to a single entry is a
/// finding instead.
pub fn import_library(
    bytes: &[u8],
    scales: &ScaleTable,
    limits: &Limits,
) -> Result<CatalogueImport, ImportError> {
    Ok(convert_library(&source::Library::parse(bytes, limits)?, scales))
}
