// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An imported layout with what the Catalogue knows of its pieces.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::ImportedJoint;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_project::api::ProjectError;
use spwk_project::api::ProjectSettings;
use spwk_project::api::ProjectSettingsError;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Connection;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingShape;
use spwk_track::api::EndpointRef;
use spwk_track::api::ImportedAs;
use spwk_track::api::Layer;
use spwk_track::api::NewDrawing;
use spwk_track::api::Piece;
use spwk_track::api::Refusal;
use spwk_track::api::Source;
use spwk_track::api::TrackPlan;

use crate::article_fit::ArticleFit;
use crate::derived_ways;
use crate::matcher::Matcher;
use crate::matcher::Recognition;

/// The most characters of the title of a Project.
const LONGEST_TITLE: usize = 200;

/// What becomes of the articles that an importer suggests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suggestions {
    /// The user did not confirm them, so only what the file says counts.
    Unconfirmed,
    /// The user confirmed them.
    Confirmed,
}

/// The pieces of an imported layout that the file calls the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceGroup {
    /// What the file calls them.
    pub label: Option<Arc<ImportedAs>>,
    /// The article that they probably are.
    pub suggestion: Option<Arc<ImportedAs>>,
    /// What the Catalogue knows of them.
    pub recognition: Recognition,
    /// Whether the file does not tell the ways, which were derived from the ends.
    pub is_derived: bool,
    /// How many there are.
    pub count: usize,
}

/// Why an imported layout makes no Project.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum LayoutImportError {
    /// There are more objects than a Project can number.
    #[error("the layout has too many objects")]
    TooManyObjects,
    /// The layout contradicts itself.
    #[error(transparent)]
    Track(#[from] Refusal),
    /// A piece has no article.
    #[error(transparent)]
    Project(#[from] ProjectError),
    /// A setting makes no sense.
    #[error(transparent)]
    Settings(#[from] ProjectSettingsError),
}

/// A Project made of an imported layout, with everything that a preview tells about it.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutImport {
    places: Places,
    project: Project,
    groups: Vec<PieceGroup>,
    problems: Vec<LayoutProblem>,
    left_out: BTreeMap<LeftOut, usize>,
    unshaped: Vec<usize>,
    drawings: usize,
    notes: usize,
    markers: usize,
}

/// A piece in the plan.
struct Placed {
    piece: Piece,
    /// For each end in the file the endpoint in the plan.
    ends: Vec<EndpointIndex>,
}

impl LayoutImport {
    /// Finds the pieces of `layout` in `catalogue`, among them the suggested ones if the user
    /// confirmed them, and makes a Project of it.
    ///
    /// # Errors
    ///
    /// The error says what contradicts the rest of the layout.
    pub fn new(
        layout: &ImportedLayout,
        catalogue: &Catalogue,
        suggestions: Suggestions,
    ) -> Result<Self, LayoutImportError> {
        let settings = settings(layout)?;
        let mut ids = Ids::default();
        let layers = layers(&layout.layers, &mut ids)?;
        let mut matcher = Matcher::new(catalogue);
        let mut groups = BTreeMap::new();
        let mut unshaped = Vec::new();
        let mut problems = layout.problems.clone();
        let mut placed = Vec::with_capacity(layout.pieces.len());
        for piece in &layout.pieces {
            let confirmed = match suggestions {
                Suggestions::Unconfirmed => None,
                Suggestions::Confirmed => piece.suggestion.as_ref(),
            };
            let label = confirmed.or(piece.label.as_ref());
            let (recognition, fit) = matcher.recognise(piece, label);
            let is_derived = fit.is_none() && !matches!(piece.shape, ImportedShape::Ways(_));
            if let (None, ImportedShape::SomeEnds { missing, .. }) = (&fit, &piece.shape) {
                problems.push(LayoutProblem {
                    line: Some(piece.line),
                    kind: LayoutProblemKind::MissingEnds(*missing),
                });
            }
            let layer = layers.get(piece.layer).ok_or(Refusal::UnknownLayer)?;
            let one = place(piece, recognition, fit).map(|(source, geometry, placement, ends)| {
                Ok::<_, LayoutImportError>(Placed {
                    piece: Piece {
                        id: ids.next()?,
                        source,
                        geometry: Some(geometry),
                        placement,
                        layer: layer.id,
                        is_locked: false,
                        heights: heights(piece, &ends),
                        bed: piece.bed,
                        imported_as: match recognition {
                            Recognition::Article(_) => None,
                            Recognition::OtherShape
                            | Recognition::Unknown
                            | Recognition::Nameless => label.cloned(),
                        },
                    },
                    ends,
                })
            });
            let one = one.transpose()?;
            if one.is_some() {
                let label = piece.label.clone();
                let group = (label, piece.suggestion.clone(), recognition, is_derived);
                *groups.entry(group).or_default() += 1;
            } else {
                unshaped.push(piece.line);
            }
            placed.push(one);
        }
        problems.sort_by_key(|problem| problem.line);
        let connections = connections(&layout.joints, &placed)?;
        let pieces = placed.into_iter().flatten().map(|one| one.piece);
        let drawings = drawings(&layout.drawings, &layers, &mut ids)?;
        let is_note = |drawing: &&DrawingObject| matches!(drawing.shape, DrawingShape::Note(_));
        let notes = drawings.iter().filter(is_note).count();
        let is_marker = |drawing: &&DrawingObject| matches!(drawing.shape, DrawingShape::Marker(_));
        let markers = drawings.iter().filter(is_marker).count();
        let all = drawings.len();
        let track = TrackPlan::from_parts(layers, pieces, connections)?.with_drawings(drawings)?;
        let articles = matcher.used.values().map(ArticleUse::of);
        Ok(Self {
            places: layout.places,
            project: Project::from_parts(settings, articles, track)?,
            groups: grouped(groups),
            problems,
            left_out: layout.left_out.clone(),
            unshaped,
            drawings: all - notes - markers,
            notes,
            markers,
        })
    }

    /// What the numbers of places in the file count.
    #[must_use]
    pub const fn places(&self) -> Places {
        self.places
    }

    /// The Project.
    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    /// Whether nothing of the file can be placed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty() && self.project.track().drawings().next().is_none()
    }

    /// The pieces by what the file calls them, those that are not recognised first.
    #[must_use]
    pub fn groups(&self) -> &[PieceGroup] {
        &self.groups
    }

    /// How many pieces have a suggested article.
    #[must_use]
    pub fn suggested(&self) -> usize {
        let groups = self.groups.iter();
        let groups = groups.filter(|group| group.suggestion.is_some());
        groups.map(|group| group.count).sum()
    }

    /// How many drawings and texts there are.
    #[must_use]
    pub const fn drawings(&self) -> usize {
        self.drawings
    }

    /// How many notes there are.
    #[must_use]
    pub const fn notes(&self) -> usize {
        self.notes
    }

    /// How many places are marked of things that the file only names.
    #[must_use]
    pub const fn markers(&self) -> usize {
        self.markers
    }

    /// What the user has to know about the file, in its order.
    #[must_use]
    pub fn problems(&self) -> &[LayoutProblem] {
        &self.problems
    }

    /// How often the file has something that is left out.
    #[must_use]
    pub const fn left_out(&self) -> &BTreeMap<LeftOut, usize> {
        &self.left_out
    }

    /// The lines of the pieces that are left out because no track can join their ends.
    #[must_use]
    pub fn unshaped(&self) -> &[usize] {
        &self.unshaped
    }
}

fn settings(layout: &ImportedLayout) -> Result<ProjectSettings, ProjectSettingsError> {
    let title = layout.title.chars().filter(|letter| !letter.is_control());
    ProjectSettings::default()
        .with_scale(layout.scale)
        .with_gauge(layout.gauge)?
        .with_title(title.take(LONGEST_TITLE).collect())
}

/// The layers of the plan, which has at least one.
fn layers(layers: &[ImportedLayer], ids: &mut Ids) -> Result<Vec<Layer>, LayoutImportError> {
    if layers.is_empty() {
        return Ok(vec![Layer::new(ids.next()?, String::new())]);
    }
    let layers = layers.iter().map(|layer| {
        Ok(Layer {
            id: ids.next()?,
            name: layer.name.clone(),
            is_visible: layer.is_visible,
            is_locked: layer.is_locked,
            is_module: layer.is_module,
            colour: layer.colour,
        })
    });
    layers.collect()
}

/// The drawings, texts and notes of the plan.
fn drawings(
    drawings: &[ImportedDrawing],
    layers: &[Layer],
    ids: &mut Ids,
) -> Result<Vec<DrawingObject>, LayoutImportError> {
    let drawings = drawings.iter().map(|drawn| {
        let layer = layers.get(drawn.layer).ok_or(Refusal::UnknownLayer)?;
        let NewDrawing { shape, look } = drawn.drawing.clone();
        Ok(DrawingObject {
            id: ids.next()?,
            layer: layer.id,
            is_locked: false,
            shape,
            look,
        })
    });
    drawings.collect()
}

/// The parts of a placed piece; `None` if no track can join its ends.
fn place(
    piece: &ImportedPiece,
    recognition: Recognition,
    fit: Option<(ArticleFit, Arc<TrackGeometry>)>,
) -> Option<(Source, Arc<TrackGeometry>, Placement, Vec<EndpointIndex>)> {
    if let (Recognition::Article(article), Some((fit, geometry))) = (recognition, fit) {
        return Some((Source::Article(article), geometry, fit.placement, fit.ends));
    }
    let geometry = match &piece.shape {
        ImportedShape::Ways(geometry) => geometry.clone(),
        ImportedShape::Ends(ends) | ImportedShape::SomeEnds { known: ends, .. } => {
            derived_ways::geometry(ends)?
        }
    };
    // The piece begins at its own origin, as every other piece of free track does.
    let first = geometry.endpoints().first().copied();
    let start = first.map_or_else(Pose::default, Pose::reversed);
    let placement = Placement::aligning(Pose::default(), start);
    let geometry = geometry.placed(placement.inverse());
    let ends = (0..geometry.endpoints().len()).map(EndpointIndex).collect();
    Some((Source::Free, Arc::new(geometry), placement, ends))
}

/// The heights of a piece by the endpoint in the plan that each end in the file became.
fn heights(piece: &ImportedPiece, ends: &[EndpointIndex]) -> BTreeMap<EndpointIndex, Length> {
    let heights = piece.heights.iter();
    let heights = heights.filter_map(|(end, height)| Some((*ends.get(*end)?, *height)));
    heights.collect()
}

/// The joints of the pieces that are in the plan.
fn connections(
    joints: &[ImportedJoint],
    placed: &[Option<Placed>],
) -> Result<Vec<Connection>, Refusal> {
    let end = |ImportedEnd { piece, end }| {
        let place = placed.get(piece).ok_or(Refusal::UnknownPiece)?;
        let Some(place) = place else {
            return Ok(None);
        };
        let index = place.ends.get(end).ok_or(Refusal::UnknownEndpoint)?;
        Ok::<_, Refusal>(Some(EndpointRef {
            piece: place.piece.id,
            index: *index,
        }))
    };
    let joints = joints.iter().filter_map(|joint| {
        let [one, other] = joint.ends;
        let ends = end(one).and_then(|one| Ok((one, end(other)?)));
        match ends {
            Ok((Some(one), Some(other))) => {
                Some(Ok(Connection::insulated(one, other, joint.insulation)))
            }
            Ok(_) => None,
            Err(refusal) => Some(Err(refusal)),
        }
    });
    joints.collect()
}

type GroupKey = (
    Option<Arc<ImportedAs>>,
    Option<Arc<ImportedAs>>,
    Recognition,
    bool,
);

fn grouped(groups: BTreeMap<GroupKey, usize>) -> Vec<PieceGroup> {
    let groups = groups.into_iter();
    let groups = groups.map(
        |((label, suggestion, recognition, is_derived), count)| PieceGroup {
            label,
            suggestion,
            recognition,
            is_derived,
            count,
        },
    );
    let mut groups: Vec<_> = groups.collect();
    groups.sort_by_key(|group| match group.recognition {
        Recognition::OtherShape => 0,
        Recognition::Unknown => 1,
        Recognition::Nameless => 2,
        Recognition::Article(_) => 3,
    });
    groups
}

/// Numbers the objects of a new plan.
#[derive(Default)]
struct Ids {
    last: Option<ObjectId>,
}

impl Ids {
    fn next(&mut self) -> Result<ObjectId, LayoutImportError> {
        let next = self.last.map_or(Some(ObjectId::FIRST), ObjectId::next);
        self.last = next;
        next.ok_or(LayoutImportError::TooManyObjects)
    }
}
