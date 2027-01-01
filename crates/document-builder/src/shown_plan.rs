// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a plan on paper shows of a Project.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::DrawingShape;
use spwk_track::api::Insulation;
use spwk_track::api::Layer;
use spwk_track::api::Note;
use spwk_track::api::Piece;
use spwk_track::api::StandIn;
use spwk_track::api::TrackPlan;

use crate::plan_document::PlanNotes;
use crate::sheet::EDGE;
use crate::shown_drawing::ShownDrawing;

/// The track and the drawing objects on the visible layers of a Project.
#[derive(Clone, Debug)]
pub(crate) struct ShownPlan<'a> {
    /// The pieces with a known shape.
    pub(crate) pieces: Vec<ShownPiece<'a>>,
    /// The pieces whose article is missing.
    pub(crate) placeholders: Vec<Placeholder<'a>>,
    /// The drawing objects other than notes.
    pub(crate) drawings: Vec<ShownDrawing<'a>>,
    /// The joints between pieces on visible layers, with the direction of the track there.
    pub(crate) joints: Vec<(Pose, Insulation)>,
    /// The notes in the order of their numbers.
    pub(crate) notes: Vec<ShownNote<'a>>,
    /// The visible layers that hold a piece or a drawing object, except a note.
    pub(crate) layers: BTreeMap<ObjectId, &'a Layer>,
    /// The collections of other tools that articles of the plan come from (ADR-0020), in the order
    /// of their marks.
    pub(crate) sources: Vec<&'a ThirdPartySource>,
    /// The extent of everything in the sizes of the layout.
    extent: Bounds,
}

/// A piece of track on the plan.
#[derive(Clone, Debug)]
pub(crate) struct ShownPiece<'a> {
    pub(crate) piece: &'a Arc<Piece>,
    /// The first of the curves in its middle, which its words stand beside.
    pub(crate) main: Curve,
    /// Those of the curves that the plan shows, each with its extent.
    pub(crate) curves: Vec<(Curve, Bounds)>,
    bounds: Bounds,
}

/// A piece of track without a known shape.
#[derive(Clone, Debug)]
pub(crate) struct Placeholder<'a> {
    pub(crate) piece: &'a Arc<Piece>,
    pub(crate) stand_in: StandIn,
    bounds: Bounds,
}

/// A note on the plan.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShownNote<'a> {
    pub(crate) number: usize,
    pub(crate) id: ObjectId,
    pub(crate) note: &'a Note,
}

impl<'a> ShownPlan<'a> {
    /// What is visible of `project`, or `None` if there is nothing.
    pub(crate) fn of(project: &'a Project, notes: PlanNotes) -> Option<Self> {
        let mut shown = Self {
            pieces: Vec::new(),
            placeholders: Vec::new(),
            drawings: Vec::new(),
            joints: Vec::new(),
            notes: Vec::new(),
            layers: BTreeMap::new(),
            sources: Vec::new(),
            extent: Bounds::default(),
        };
        shown.add_track(project);
        shown.add_drawings(project.track(), notes);
        shown.add_joints(project.track());
        let pieces = shown.pieces.iter().map(|shown| shown.bounds);
        let placeholders = shown.placeholders.iter().map(|shown| shown.bounds);
        let drawings = shown.drawings.iter().map(|drawing| drawing.bounds);
        let notes = shown.notes.iter().map(|shown| Bounds::at(shown.note.at));
        let all = pieces.chain(placeholders).chain(drawings).chain(notes);
        shown.extent = all.reduce(Bounds::union)?;
        Some(shown)
    }

    fn add_track(&mut self, project: &'a Project) {
        let plan = project.track();
        let layers = visible_layers(plan);
        for piece in plan.pieces() {
            let Some(layer) = layers.get(&piece.layer) else {
                continue;
            };
            let curves = piece.curves().into_iter();
            let curves: Vec<_> = curves.map(|curve| (curve, curve.bounds())).collect();
            let bounds = curves.iter().map(|(_, bounds)| *bounds);
            let bounds = bounds.reduce(Bounds::union);
            if let (Some((main, _)), Some(bounds)) = (curves.first(), bounds) {
                self.pieces.push(ShownPiece {
                    piece,
                    main: *main,
                    curves,
                    bounds,
                });
            } else if let Some(stand_in) = plan.stand_in(piece.id) {
                let joints = Bounds::around(stand_in.joints.iter().copied());
                let place = Bounds::at(stand_in.place);
                let bounds = joints.map_or(place, |joints| joints.union(place));
                self.placeholders.push(Placeholder {
                    piece,
                    stand_in,
                    bounds,
                });
            } else {
                continue;
            }
            self.layers.insert(layer.id, layer);
            if let Some(source) = source_of(project, piece)
                && self.mark_of(source).is_none()
            {
                self.sources.push(source);
            }
        }
    }

    fn add_drawings(&mut self, plan: &'a TrackPlan, notes: PlanNotes) {
        let layers = visible_layers(plan);
        for drawing in plan.drawings() {
            let Some(layer) = layers.get(&drawing.layer) else {
                continue;
            };
            if let DrawingShape::Note(note) = &drawing.shape {
                if notes != PlanNotes::LeftOut {
                    self.notes.push(ShownNote {
                        number: self.notes.len() + 1,
                        id: drawing.id,
                        note,
                    });
                }
            } else {
                self.layers.insert(layer.id, layer);
                self.drawings.extend(ShownDrawing::of(drawing));
            }
        }
    }

    fn add_joints(&mut self, plan: &TrackPlan) {
        for connection in plan.connections() {
            let [one, other] = connection.ends();
            let is_drawn = [one, other].iter().all(|end| {
                plan.piece(end.piece)
                    .is_some_and(|piece| self.layers.contains_key(&piece.layer))
            });
            // A placeholder does not know where its ends are.
            let pose = plan.endpoint(one).or_else(|| plan.endpoint(other));
            if let Some(pose) = pose.filter(|_| is_drawn) {
                self.joints.push((pose, connection.insulation()));
            }
        }
    }

    /// The extent of everything on a plan of this scale, where small text is larger than on the
    /// layout.
    pub(crate) fn bounds(&self, scale: Scale) -> Bounds {
        let drawings = self.drawings.iter();
        let bounds = drawings.map(|drawing| drawing.bounds_at(scale));
        bounds.fold(self.extent, Bounds::union)
    }

    /// The part of the plan that reaches into `view`, with the numbers and marks of the whole.
    pub(crate) fn within(&self, view: Bounds, scale: Scale) -> Self {
        // The edges of a bridge and the marks of joints reach beyond the middle of the track.
        let around = view.grown(EDGE * scale.ratio());
        let pieces = self.pieces.iter().filter(|shown| shown.bounds.meets(view));
        let pieces = pieces.map(|shown| {
            let curves = shown.curves.iter();
            let curves = curves.filter(|(_, bounds)| bounds.meets(around));
            ShownPiece {
                curves: curves.copied().collect(),
                ..*shown
            }
        });
        let placeholders = self.placeholders.iter();
        let placeholders = placeholders.filter(|shown| shown.bounds.meets(view));
        let drawings = self.drawings.iter();
        let drawings = drawings.filter_map(|drawing| drawing.within(view, scale));
        let joints = self.joints.iter();
        let joints = joints.filter(|(pose, _)| around.contains(pose.position));
        let notes = self.notes.iter();
        let notes = notes.filter(|shown| view.contains(shown.note.at));
        Self {
            pieces: pieces.collect(),
            placeholders: placeholders.cloned().collect(),
            drawings: drawings.collect(),
            joints: joints.copied().collect(),
            notes: notes.copied().collect(),
            layers: self.layers.clone(),
            sources: self.sources.clone(),
            extent: self.extent,
        }
    }

    /// Whether something of the plan lies in `view`.
    pub(crate) fn reaches_into(&self, view: Bounds, scale: Scale) -> bool {
        let mut pieces = self.pieces.iter();
        let mut placeholders = self.placeholders.iter();
        let mut drawings = self.drawings.iter();
        let mut notes = self.notes.iter();
        pieces.any(|shown| shown.bounds.meets(view))
            || placeholders.any(|shown| shown.bounds.meets(view))
            || drawings.any(|drawing| drawing.reaches_into(view, scale))
            || notes.any(|shown| view.contains(shown.note.at))
    }

    /// How many pieces of track there are.
    pub(crate) const fn piece_count(&self) -> usize {
        self.pieces.len() + self.placeholders.len()
    }

    /// The words that stand on the plan, each text on one line.
    pub(crate) fn words(&self) -> Vec<String> {
        let figures = self.drawings.iter().flat_map(ShownDrawing::figures);
        let texts = figures.filter_map(|figure| {
            let DrawingShape::Text(label) = figure.shape else {
                return None;
            };
            Some(label.lines().collect::<Vec<_>>().join(" "))
        });
        texts.collect()
    }

    /// The letter that marks the articles of `source`, or `None` if the plan has none of it.
    pub(crate) fn mark_of(&self, source: &ThirdPartySource) -> Option<String> {
        let mut sources = self.sources.iter();
        let place = sources.position(|one| is_same_collection(one, source))?;
        Some(letters(place))
    }
}

/// The data of another tool that the article of `piece` comes from.
pub(crate) fn source_of<'a>(project: &'a Project, piece: &Piece) -> Option<&'a ThirdPartySource> {
    match project.article(piece.source.article()?)? {
        ArticleUse::Referenced(reference) => Some(&reference.source),
        ArticleUse::Embedded(article) => match &article.origin {
            Origin::ThirdParty(source) => Some(source),
            Origin::Own | Origin::Bundled { .. } => None,
        },
        ArticleUse::Lost(_) => None,
    }
}

fn is_same_collection(one: &ThirdPartySource, other: &ThirdPartySource) -> bool {
    one.tool == other.tool && one.collection == other.collection
}

/// A, B … Z, AA, AB … for the places from 0.
fn letters(mut place: usize) -> String {
    let alphabet = || 'A'..='Z';
    let count = alphabet().count();
    let mut letters = Vec::new();
    loop {
        letters.extend(alphabet().nth(place % count));
        let Some(before) = (place / count).checked_sub(1) else {
            break;
        };
        place = before;
    }
    letters.into_iter().rev().collect()
}

fn visible_layers(plan: &TrackPlan) -> BTreeMap<ObjectId, &Layer> {
    let mut layers = plan.layers_by_id();
    layers.retain(|_, layer| layer.is_visible);
    layers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_go_on_after_the_alphabet() {
        for (place, expected) in [(0, "A"), (25, "Z"), (26, "AA"), (51, "AZ"), (52, "BA")] {
            assert_eq!(letters(place), expected);
        }
    }
}
