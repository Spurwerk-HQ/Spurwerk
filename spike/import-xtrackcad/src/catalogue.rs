// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::finding::Finding;
use crate::geometry::Point;
use crate::omission::Omissions;
use crate::plan::{End, TrackKind, TrackPath};
use crate::style::{Shape, TextStyle};
use crate::vehicle::VehicleModel;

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
    /// What was left out on purpose.
    pub omitted: Omissions,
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
    pub outline: Vec<Shape>,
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
    /// How it is drawn.
    pub style: TextStyle,
}

/// A height in which a pier is made.
#[derive(Clone, Debug, PartialEq)]
pub struct PierHeight {
    /// The height.
    pub height_mm: f64,
    /// The name of the pier of this height; often its number, and empty where the file gives none.
    pub name: String,
}

/// An article without track, such as a building.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureEntry {
    /// What names it.
    pub label: EntryLabel,
    /// Its outline from above.
    pub outline: Vec<Shape>,
    /// The texts in its outline.
    pub texts: Vec<OutlineText>,
    /// The heights in which a pier is made; empty for any other article.
    pub pier_heights: Vec<PierHeight>,
}

/// A vehicle article.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleEntry {
    /// What names it.
    pub label: EntryLabel,
    /// The model.
    pub model: VehicleModel,
}
