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
use spwk_track::api::Insulation;
use spwk_track::api::NewDrawing;
use spwk_track::api::TrackBed;
use spwk_track::api::TrackPlan;

use crate::imported_vehicles::ImportedVehicle;

/// A layout as a file describes it. Points are in millimetres on the layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportedLayout {
    /// What the numbers of places in the file count.
    pub places: Places,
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
    /// The vehicles of its user, which belong to no layout.
    pub vehicles: Vec<ImportedVehicle>,
    /// The ends that are joined, each in one joint at most.
    pub joints: Vec<ImportedJoint>,
    /// What the user has to know, in the order of the file.
    pub problems: Vec<LayoutProblem>,
    /// How often the file has something that is left out.
    pub left_out: BTreeMap<LeftOut, usize>,
}

impl ImportedLayout {
    /// The most layers that an importer reads.
    pub const MOST_LAYERS: usize = TrackPlan::MOST_LAYERS;
    /// The most figures and curves of all drawings together that an importer reads, as
    /// [`drawn_size`](crate::api::drawn_size) counts them. So many fit into a plan.
    pub const MOST_DRAWN: usize = TrackPlan::MOST_DRAWN_PARTS;
}

impl ImportedPiece {
    /// The most ends of a piece, one for each degree of a turntable.
    pub const MOST_ENDS: usize = 360;
}

/// What the number of a place in a file counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Places {
    /// The lines of a file of text.
    #[default]
    Lines,
    /// The objects of a file that has no lines.
    Objects,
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
    /// The [place](Places) where the file describes it, from 1.
    pub line: usize,
    /// What the file calls it, if it names an article.
    pub label: Option<Arc<ImportedAs>>,
    /// The article that it probably is, which the file does not say. It counts for nothing until
    /// the user confirms it.
    pub suggestion: Option<Arc<ImportedAs>>,
    /// The scale, if it is known.
    pub scale: Option<Scale>,
    /// The shape on the layout.
    pub shape: ImportedShape,
    /// The number of its layer, from 0.
    pub layer: usize,
    /// The heights of its ends that the file sets, by the number of the end from 0.
    pub heights: BTreeMap<usize, Length>,
    /// What it lies on and what covers it.
    pub bed: TrackBed,
}

/// The shape of a piece of track.
#[derive(Clone, Debug, PartialEq)]
pub enum ImportedShape {
    /// The file tells the ways through the piece.
    Ways(TrackGeometry),
    /// The file only tells the ends, looking away from the piece.
    Ends(Vec<Pose>),
    /// The file only tells some of the ends, looking away from the piece.
    SomeEnds {
        /// These ends, at least one.
        known: Vec<Pose>,
        /// How many more there are.
        missing: usize,
    },
}

impl ImportedShape {
    /// The known ends, looking away from the piece.
    #[must_use]
    pub fn ends(&self) -> &[Pose] {
        match self {
            Self::Ways(geometry) => geometry.endpoints(),
            Self::Ends(ends) | Self::SomeEnds { known: ends, .. } => ends,
        }
    }
}

/// A drawing, a text or a note of an imported layout.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedDrawing {
    /// The [place](Places) where the file describes it, from 1.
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

/// Two ends that are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportedJoint {
    /// The ends.
    pub ends: [ImportedEnd; 2],
    /// The rails that it interrupts, seen from the first end looking away from its piece.
    pub insulation: Insulation,
}

impl ImportedJoint {
    /// A joint that conducts.
    #[must_use]
    pub const fn new(ends: [ImportedEnd; 2]) -> Self {
        Self {
            ends,
            insulation: Insulation::None,
        }
    }
}

/// Something in the file that the user has to know.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutProblem {
    /// The [place](Places) in the file, from 1; `None` if it concerns the whole file.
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
    /// The file does not tell the scale.
    NoScale,
    /// The scale with this name is not known.
    UnknownScale(String),
    /// No track can have the gauge that the file tells.
    NoGauge,
    /// A text is longer than a Project stores and lacks its end.
    CutText,
    /// What the file calls the article is longer than a Project stores and is left out.
    LongLabel,
    /// The entry cannot be read and is left out.
    Damaged,
    /// The entry is of this kind, which the importer does not know.
    UnknownKind(String),
    /// The end is joined to nothing that the file holds.
    LooseEnd,
    /// The file does not tell where so many ends of the piece are.
    MissingEnds(usize),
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
    /// Heights that the Project has no place for, such as those of drawings.
    Heights,
    /// Prices, condition and dates of vehicles.
    VehicleValues,
    /// Vehicles beyond [`ImportedVehicles::MOST_VEHICLES`](crate::api::ImportedVehicles::MOST_VEHICLES).
    MoreVehicles,
    /// Signals, sensors, blocks and other parts of the control.
    Controls,
    /// Drawings and texts of which nothing can be seen.
    Drawings,
    /// The sizes of the timber of benchwork.
    Timber,
    /// Frames around texts.
    TextFrames,
    /// The font and the size of texts.
    TextLook,
    /// Lines and areas that let shine through what lies below.
    Transparency,
    /// The look of track, such as its colour and the width of its rails.
    TrackLook,
    /// Links between layers and settings of a layer.
    LayerSettings,
    /// Pictures and documents that the file holds beside the layout.
    Attachments,
    /// The size of the room.
    Room,
    /// How the other program shows the plan.
    View,
}
