// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::finding::Finding;
use crate::geometry::{Point, Segment};
use crate::plan::{End, TrackKind, TrackPath};

/// The entries of a parameter file in Spurwerk's terms.
///
/// They are data of a third party: a Project references them and never embeds them (ADR-0020
/// rule 1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogueImport {
    /// The name of the file's contents, which is the origin of every entry.
    pub name: String,
    /// The track articles.
    pub tracks: Vec<TrackEntry>,
    /// The articles without track.
    pub structures: Vec<StructureEntry>,
    /// The vehicle articles.
    pub vehicles: Vec<VehicleEntry>,
    /// What could not be taken over as it stands.
    pub findings: Vec<Finding>,
}

/// What names an entry.
#[derive(Clone, Debug, PartialEq)]
pub struct EntryLabel {
    /// The line in the parameter file.
    pub line: usize,
    /// The manufacturer; empty where the file gives none.
    pub brand: String,
    /// The article number; `None` where the file gives none.
    pub number: Option<String>,
    /// The name or description.
    pub name: String,
    /// The heading in the file, often the track system or product line.
    pub heading: String,
    /// The name of the scale; `None` for an article that fits every scale.
    pub scale: Option<String>,
}

/// A track article.
///
/// Its coordinates are millimetres from the article's own origin.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackEntry {
    /// What names it.
    pub label: EntryLabel,
    /// What kind of piece it is.
    pub kind: TrackKind,
    /// The gauge, where the scale table knows it.
    pub gauge_mm: Option<f64>,
    /// Its ends.
    pub ends: Vec<End>,
    /// The ways through it.
    pub paths: Vec<TrackPath>,
    /// What it draws besides its track.
    pub outline: Vec<Segment>,
    /// The smallest and the largest length of an adjustable piece.
    pub adjustable_mm: Option<(f64, f64)>,
}

/// A text of an article's drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct OutlineText {
    /// Where it starts.
    pub position: Point,
    /// The text.
    pub text: String,
}

/// An article without track, such as a building.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureEntry {
    /// What names it.
    pub label: EntryLabel,
    /// Its outline from above.
    pub outline: Vec<Segment>,
    /// The texts in its outline.
    pub texts: Vec<OutlineText>,
}

/// A vehicle article with its measures on the layout.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleEntry {
    /// What names it.
    pub label: EntryLabel,
    /// The vehicle the model stands for.
    pub prototype: String,
    /// The length of the body.
    pub length_mm: f64,
    /// The width of the body.
    pub width_mm: f64,
    /// The distance of the bogie centres; `None` where the file says 0.
    pub bogie_distance_mm: Option<f64>,
    /// The length over couplers.
    pub coupled_length_mm: f64,
}
