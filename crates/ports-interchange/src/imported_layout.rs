// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the file of another program says about a layout, in our terms and before anything of it is
//! matched to the Catalogue (R-IO-2, R-IO-17).

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Colour;
use spwk_track::api::ImportedAs;
use spwk_track::api::NewDrawing;

/// A layout as a file describes it. Points are in millimetres on the layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportedLayout {
    /// The title, or an empty text.
    pub title: String,
    /// The scale, if it is known.
    pub scale: Option<Scale>,
    /// The gauge, if it is known.
    pub gauge: Option<Length>,
    /// The layers, the lowest first.
    pub layers: Vec<ImportedLayer>,
    /// The track.
    pub pieces: Vec<ImportedPiece>,
    /// The drawings, texts and notes, the lowest first.
    pub drawings: Vec<ImportedDrawing>,
    /// The ends that are joined, each in one joint at most.
    pub joints: Vec<[ImportedEnd; 2]>,
    /// What the user has to know, in the order of the file.
    pub problems: Vec<LayoutProblem>,
    /// How often the file has something that is left out.
    pub left_out: BTreeMap<LeftOut, usize>,
}

/// A layer of an imported layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedLayer {
    /// The name.
    pub name: String,
    /// Whether it is shown.
    pub is_visible: bool,
    /// Whether it is locked against changes.
    pub is_locked: bool,
    /// Whether it is a module of its own.
    pub is_module: bool,
    /// The colour of its track, if it has one.
    pub colour: Option<Colour>,
}

/// A piece of track of an imported layout.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedPiece {
    /// Where the file describes it, from 1.
    pub line: usize,
    /// What the file calls it, if it names an article.
    pub label: Option<Arc<ImportedAs>>,
    /// The scale, if it is known.
    pub scale: Option<Scale>,
    /// The shape on the layout.
    pub shape: ImportedShape,
    /// The number of its layer, from 0.
    pub layer: usize,
}

/// The shape of a piece of track.
#[derive(Clone, Debug, PartialEq)]
pub enum ImportedShape {
    /// The file tells the ways through the piece.
    Ways(TrackGeometry),
    /// The file only tells the ends, looking away from the piece.
    Ends(Vec<Pose>),
}

impl ImportedShape {
    /// The ends, looking away from the piece.
    #[must_use]
    pub fn ends(&self) -> &[Pose] {
        match self {
            Self::Ways(geometry) => geometry.endpoints(),
            Self::Ends(ends) => ends,
        }
    }
}

/// A drawing, a text or a note of an imported layout.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedDrawing {
    /// Where the file describes it, from 1.
    pub line: usize,
    /// The number of its layer, from 0.
    pub layer: usize,
    /// What it shows on the layout and how.
    pub drawing: NewDrawing,
}

/// An end of a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImportedEnd {
    /// The number of the piece, from 0.
    pub piece: usize,
    /// The number of its end, from 0.
    pub end: usize,
}

/// Something in the file that the user has to know.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutProblem {
    /// Where it is in the file, from 1; `None` if it concerns the whole file.
    pub line: Option<usize>,
    /// What it is.
    pub kind: LayoutProblemKind,
}

/// What is wrong or missing.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum LayoutProblemKind {
    /// The file ends too early.
    CutOff,
    /// The scale with this name is not known.
    UnknownScale(String),
    /// The entry cannot be read and is left out.
    Damaged,
    /// The entry is of this kind, which the importer does not know.
    UnknownKind(String),
    /// The end is joined to nothing that the file holds.
    LooseEnd,
    /// The two ends of a joint lie this far apart.
    Gap(Length),
    /// The ways do not fit the ends of the piece.
    BrokenWays,
    /// The note belongs to the document with this name, which the file does not hold. The name comes
    /// without the folders, which tell something about the computer of the author (R-SEC-3).
    MissingDocument(String),
}

/// A kind of thing that an import leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LeftOut {
    /// Heights and grades.
    Heights,
    /// Buildings and other objects beside the track.
    Buildings,
    /// Vehicles.
    Vehicles,
    /// Signals, sensors, blocks and other parts of the control.
    Controls,
    /// Drawings and texts of which nothing can be seen.
    Drawings,
    /// Which drawings belong together.
    DrawingGroups,
    /// What a line stands for, such as the edge of the table or a piece of benchwork.
    LineMeaning,
    /// Frames around texts.
    TextFrames,
    /// The look of track, such as sleepers, bridges and tunnels.
    TrackLook,
    /// Links between layers and settings of a layer.
    LayerSettings,
    /// The size of the room.
    Room,
    /// How the other program shows the plan.
    View,
}
