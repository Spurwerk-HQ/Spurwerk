// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::finding::Finding;
use crate::geometry::{Point, Segment};
use crate::omission::Omissions;
use crate::scales::Scale;
use crate::style::{Colour, Shape, TextStyle};
use crate::vehicle::OwnedVehicle;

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
    /// The vehicles the user owns, which belong to the Collection and not to a Project.
    pub vehicles: Vec<OwnedVehicle>,
    /// What could not be taken over as it stands.
    pub findings: Vec<Finding>,
    /// What was left out on purpose.
    pub omitted: Omissions,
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
    /// Whether it is a module.
    pub is_module: bool,
    /// The colour of its objects; `None` where the layer has none of its own.
    pub colour: Option<Colour>,
    /// The numbers of the layers that are shown and hidden with it.
    pub linked: Vec<usize>,
    /// Its own settings; `None` where those of the layout hold.
    pub settings: Option<LayerSettings>,
}

/// The settings of a layer that differ from those of the layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerSettings {
    /// The radius below which a check warns; `None` where the file says 0.
    pub smallest_radius_mm: Option<f64>,
    /// The grade above which a check warns; `None` where the file says 0.
    pub largest_grade_percent: Option<f64>,
    /// The sleepers of its track.
    pub sleepers: SleeperMeasures,
}

/// The measures of sleepers on the layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SleeperMeasures {
    /// Across the track.
    pub length_mm: f64,
    /// Along the track.
    pub width_mm: f64,
    /// The spacing of the sleepers along the track, as the file states it.
    pub spacing_mm: f64,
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

/// How a track piece lies on the layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TrackLook {
    /// Whether it has sleepers; a piece set into a street has none.
    pub has_sleepers: bool,
    /// Whether it lies on a bridge.
    pub is_on_bridge: bool,
    /// Whether it lies on roadbed.
    pub has_roadbed: bool,
}

/// The pit and the bridge of a turntable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turntable {
    /// The centre of the pit.
    pub centre: Point,
    /// The radius of the pit.
    pub radius_mm: f64,
    /// The number of the end the bridge points to, where the piece has that end.
    pub bridge_end: Option<usize>,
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
    /// How it lies on the layout.
    pub look: TrackLook,
    /// The pit and the bridge of a turntable.
    pub turntable: Option<Turntable>,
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
    /// Its shapes, the lowest first.
    pub shapes: Vec<Shape>,
}

/// What a note leads to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Attachment {
    /// A web page, by its address.
    Web(String),
    /// A document, by its file name without the path. The user has to attach the file.
    Document(String),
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
    /// How it is drawn; `None` for a note and the name of a station.
    pub style: Option<TextStyle>,
    /// What a note leads to.
    pub attachment: Option<Attachment>,
}
