// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::finding::Finding;
use crate::geometry::{Point, Segment};
use crate::scales::Scale;

/// A layout in Spurwerk's terms, ready for the preview and for the edits of a Project.
///
/// Lengths are millimetres on the layout. Angles are degrees counter-clockwise from the x axis.
/// Tracks, ends and layers are numbered from 0 in the order of their lists.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportPlan {
    /// The title of the layout.
    pub title: String,
    /// The note about the whole layout.
    pub note: Option<String>,
    /// The name of the scale in the file.
    pub scale_name: String,
    /// The scale, where the scale table knows it.
    pub scale: Option<Scale>,
    /// The corner of the room opposite the origin.
    pub room: Option<Point>,
    /// The layers.
    pub layers: Vec<PlanLayer>,
    /// The track pieces.
    pub tracks: Vec<Track>,
    /// The connections between track pieces.
    pub joints: Vec<Joint>,
    /// The drawings.
    pub drawings: Vec<Drawing>,
    /// The texts on the plan.
    pub labels: Vec<Label>,
    /// How many vehicles the file holds. They belong to the Collection, not to a Project.
    pub vehicles: usize,
    /// What could not be taken over as it stands.
    pub findings: Vec<Finding>,
}

/// A layer.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanLayer {
    /// The name; `None` where the file gives none.
    pub name: Option<String>,
    /// Whether it is shown.
    pub is_visible: bool,
    /// Whether it is locked.
    pub is_locked: bool,
}

/// The article a piece was built from, as the file names it.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ArticleRef {
    /// The manufacturer.
    pub brand: String,
    /// The article number.
    pub number: String,
    /// The name or description.
    pub name: String,
}

/// Where the geometry of a track piece comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum TrackSource {
    /// An article to look up in the Catalogue. The piece's ends and paths come from the file and
    /// serve to check the match.
    Article(ArticleRef),
    /// Track without an article.
    Free,
}

/// What kind of piece a track is.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TrackKind {
    /// One path between two ends.
    Plain,
    /// One path that stops within the piece, such as a buffer stop.
    DeadEnd,
    /// Paths that depend on a turnout position.
    Turnout,
    /// Several paths that are always open.
    Crossing,
    /// A turntable.
    Turntable,
    /// Any other piece.
    Other,
}

/// A placed track piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// The line in the layout file.
    pub line: usize,
    /// What it is.
    pub kind: TrackKind,
    /// Where its geometry comes from.
    pub source: TrackSource,
    /// The gauge, where the scale table knows it.
    pub gauge_mm: Option<f64>,
    /// The number of its layer.
    pub layer: usize,
    /// Whether it is hidden, such as in a tunnel.
    pub is_hidden: bool,
    /// Its ends.
    pub ends: Vec<End>,
    /// The ways through it.
    pub paths: Vec<TrackPath>,
}

/// One end of a track piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    /// Where it lies.
    pub position: Point,
    /// The direction in which a train leaves the piece here, from 0 to below 360.
    pub direction_deg: f64,
    /// The height the user set.
    pub height_mm: Option<f64>,
}

/// One way through a track piece.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackPath {
    /// The number of the end where it starts.
    pub from_end: usize,
    /// The number of the end where it leads; `None` where the track stops within the piece, as at a
    /// buffer stop or a catch point.
    pub to_end: Option<usize>,
    /// The turnout position that opens it, as the file names it; `None` where it is always open.
    pub position: Option<String>,
    /// The curve in the direction from the first end.
    pub segments: Vec<Segment>,
}

/// One end of one track piece.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct EndRef {
    /// The number of the track piece.
    pub track: usize,
    /// The number of the end.
    pub end: usize,
}

/// A connection of two ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    /// The end of the piece with the lower number.
    pub first: EndRef,
    /// The other end.
    pub second: EndRef,
}

/// What a drawing stands for.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DrawingUse {
    /// A free drawing.
    Sketch,
    /// The edge of the table.
    TableEdge,
    /// Benchwork.
    Benchwork,
    /// A dimension line.
    Dimension,
    /// The outline of a building or another article without track.
    Structure,
}

/// A drawing on the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// The line in the layout file.
    pub line: usize,
    /// What it stands for.
    pub purpose: DrawingUse,
    /// The article it shows.
    pub article: Option<ArticleRef>,
    /// The number of its layer.
    pub layer: usize,
    /// Its curves.
    pub segments: Vec<Segment>,
}

/// A text on the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    /// The number of its layer.
    pub layer: usize,
    /// Where it starts.
    pub position: Point,
    /// The text, which may have several lines.
    pub text: String,
}
