// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An imported layout with what the Catalogue knows of its pieces.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LeftOut;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_project::api::ProjectError;
use spwk_project::api::ProjectSettings;
use spwk_project::api::ProjectSettingsError;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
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

use crate::article_fit;
use crate::article_fit::ArticleFit;
use crate::derived_ways;

/// How far two scales may differ and still be one, as a share, since H0 is 1:87 and 1:87.1.
const SAME_SCALE: f64 = 0.02;
/// The most characters of the title of a Project.
const LONGEST_TITLE: usize = 200;

/// What the Catalogue knows of an imported piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Recognition {
    /// The article has the same shape, so the piece refers to it.
    Article(ArticleId),
    /// The article with this number has another shape, so the piece is free track.
    OtherShape,
    /// No article has the number in this scale, so the piece is free track.
    Unknown,
    /// The file names no article, so the piece is free track.
    Nameless,
}

/// The pieces of an imported layout that the file calls the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceGroup {
    /// What the file calls them.
    pub label: Option<Arc<ImportedAs>>,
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
    project: Project,
    groups: Vec<PieceGroup>,
    problems: Vec<LayoutProblem>,
    left_out: BTreeMap<LeftOut, usize>,
    unshaped: Vec<usize>,
    drawings: usize,
    notes: usize,
}

/// A piece in the plan.
struct Placed {
    piece: Piece,
    /// For each end in the file the endpoint in the plan.
    ends: Vec<EndpointIndex>,
}

impl LayoutImport {
    /// Finds the pieces of `layout` in `catalogue` and makes a Project of it.
    ///
    /// # Errors
    ///
    /// The error says what contradicts the rest of the layout.
    pub fn new(layout: ImportedLayout, catalogue: &Catalogue) -> Result<Self, LayoutImportError> {
        let settings = settings(&layout)?;
        let mut ids = Ids::default();
        let layers = layers(&layout.layers, &mut ids)?;
        let mut matcher = Matcher::new(catalogue);
        let mut groups = BTreeMap::new();
        let mut unshaped = Vec::new();
        let mut placed = Vec::with_capacity(layout.pieces.len());
        for piece in &layout.pieces {
            let (recognition, fit) = matcher.recognise(piece);
            let is_derived = fit.is_none() && matches!(piece.shape, ImportedShape::Ends(_));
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
                        imported_as: match recognition {
                            Recognition::Article(_) => None,
                            Recognition::OtherShape
                            | Recognition::Unknown
                            | Recognition::Nameless => piece.label.clone(),
                        },
                    },
                    ends,
                })
            });
            let one = one.transpose()?;
            if one.is_some() {
                let group = (piece.label.clone(), recognition, is_derived);
                *groups.entry(group).or_default() += 1;
            } else {
                unshaped.push(piece.line);
            }
            placed.push(one);
        }
        let connections = connections(&layout.joints, &placed)?;
        let pieces = placed.into_iter().flatten().map(|one| one.piece);
        let drawings = drawings(&layout.drawings, &layers, &mut ids)?;
        let is_note = |drawing: &&DrawingObject| matches!(drawing.shape, DrawingShape::Note(_));
        let notes = drawings.iter().filter(is_note).count();
        let all = drawings.len();
        let track = TrackPlan::from_parts(layers, pieces, connections)?.with_drawings(drawings)?;
        let articles = matcher.used.values().map(ArticleUse::of);
        Ok(Self {
            project: Project::from_parts(settings, articles, track)?,
            groups: grouped(groups),
            problems: layout.problems,
            left_out: layout.left_out,
            unshaped,
            drawings: all - notes,
            notes,
        })
    }

    /// The Project.
    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    /// Whether nothing of the file can be placed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty() && self.drawings == 0 && self.notes == 0
    }

    /// The pieces by what the file calls them, those that are not recognised first.
    #[must_use]
    pub fn groups(&self) -> &[PieceGroup] {
        &self.groups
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
        ImportedShape::Ends(ends) => derived_ways::geometry(ends)?,
    };
    // The piece begins at its own origin, as every other piece of free track does.
    let first = geometry.endpoints().first().copied();
    let start = first.map_or_else(Pose::default, Pose::reversed);
    let placement = Placement::aligning(Pose::default(), start);
    let geometry = geometry.placed(placement.inverse());
    let ends = (0..geometry.endpoints().len()).map(EndpointIndex).collect();
    Some((Source::Free, Arc::new(geometry), placement, ends))
}

/// The joints of the pieces that are in the plan.
fn connections(
    joints: &[[ImportedEnd; 2]],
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
    let joints = joints.iter().filter_map(|[one, other]| {
        let ends = end(*one).and_then(|one| Ok((one, end(*other)?)));
        match ends {
            Ok((Some(one), Some(other))) => Some(Ok(Connection::new(one, other))),
            Ok(_) => None,
            Err(refusal) => Some(Err(refusal)),
        }
    });
    joints.collect()
}

type GroupKey = (Option<Arc<ImportedAs>>, Recognition, bool);

fn grouped(groups: BTreeMap<GroupKey, usize>) -> Vec<PieceGroup> {
    let groups = groups.into_iter();
    let groups = groups.map(|((label, recognition, is_derived), count)| PieceGroup {
        label,
        recognition,
        is_derived,
        count,
    });
    let mut groups: Vec<_> = groups.collect();
    groups.sort_by_key(|group| match group.recognition {
        Recognition::OtherShape => 0,
        Recognition::Unknown => 1,
        Recognition::Nameless => 2,
        Recognition::Article(_) => 3,
    });
    groups
}

/// Finds pieces in the Catalogue and remembers what it found.
struct Matcher<'a> {
    catalogue: &'a Catalogue,
    /// The articles by what a file calls them.
    known: BTreeMap<Arc<ImportedAs>, Vec<Arc<Article>>>,
    used: BTreeMap<ArticleId, Arc<Article>>,
    /// The shapes of the articles in use, shared by their pieces.
    shapes: BTreeMap<ArticleId, Arc<TrackGeometry>>,
}

impl<'a> Matcher<'a> {
    const fn new(catalogue: &'a Catalogue) -> Self {
        Self {
            catalogue,
            known: BTreeMap::new(),
            used: BTreeMap::new(),
            shapes: BTreeMap::new(),
        }
    }

    fn recognise(
        &mut self,
        piece: &ImportedPiece,
    ) -> (Recognition, Option<(ArticleFit, Arc<TrackGeometry>)>) {
        let Some(label) = piece
            .label
            .as_ref()
            .filter(|label| !label.number.is_empty())
        else {
            return (Recognition::Nameless, None);
        };
        let catalogue = self.catalogue;
        let known = self.known.entry(Arc::clone(label));
        let articles = known.or_insert_with(|| articles_with(catalogue, label));
        let mut articles = articles
            .iter()
            .filter(|article| is_same_scale(piece.scale, article.track.scale))
            .peekable();
        if articles.peek().is_none() {
            return (Recognition::Unknown, None);
        }
        let mut fits = articles.filter_map(|article| {
            Some((
                article,
                article_fit::fit(&piece.shape, &article.track.geometry)?,
            ))
        });
        let Some((article, fit)) = fits.next() else {
            return (Recognition::OtherShape, None);
        };
        let shape = self.shapes.entry(article.id);
        let shape = shape.or_insert_with(|| Arc::new(article.track.geometry.clone()));
        self.used.insert(article.id, Arc::clone(article));
        let recognition = Recognition::Article(article.id);
        (recognition, Some((fit, Arc::clone(shape))))
    }
}

fn articles_with(catalogue: &Catalogue, label: &ImportedAs) -> Vec<Arc<Article>> {
    let has_brand = |article: &&Arc<Article>| {
        article.numbers.iter().any(|number| {
            number.number.eq_ignore_ascii_case(&label.number)
                && number.brand.eq_ignore_ascii_case(&label.brand)
        })
    };
    let articles = catalogue.with_number(&label.number).filter(has_brand);
    articles.map(Arc::clone).collect()
}

/// Whether the scales are one; a scale that is not known agrees with every other.
fn is_same_scale(piece: Option<Scale>, article: Scale) -> bool {
    piece.is_none_or(|piece| (piece.ratio() / article.ratio() - 1.0).abs() <= SAME_SCALE)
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
