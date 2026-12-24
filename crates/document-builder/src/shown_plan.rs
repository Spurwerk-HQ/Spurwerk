// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a plan on paper shows of a Project.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingShape;
use spwk_track::api::Layer;
use spwk_track::api::Note;
use spwk_track::api::Piece;
use spwk_track::api::TrackPlan;

use crate::annotation_drawing::readable;
use crate::plan_document::PlanNotes;

/// The track and the drawing objects on the visible layers of a Project.
#[derive(Debug)]
pub(crate) struct ShownPlan<'a> {
    /// The pieces with the curves in their middle.
    pub(crate) pieces: Vec<(&'a Arc<Piece>, Vec<Curve>)>,
    /// The drawing objects other than notes.
    pub(crate) drawings: Vec<&'a DrawingObject>,
    /// The notes in the order of their numbers.
    pub(crate) notes: Vec<(ObjectId, &'a Note)>,
    /// The visible layers that hold a piece or a drawing object, except a note.
    pub(crate) layers: BTreeMap<ObjectId, &'a Layer>,
    /// The extent of everything in the sizes of the layout.
    extent: Bounds,
}

impl<'a> ShownPlan<'a> {
    /// What is visible of `project`, or `None` if there is nothing.
    pub(crate) fn of(project: &'a Project, notes: PlanNotes) -> Option<Self> {
        let plan = project.track();
        let mut layers = BTreeMap::new();
        let mut pieces = Vec::new();
        for piece in plan.pieces() {
            let curves = piece.curves();
            if let Some(layer) = visible(plan, piece.layer)
                && !curves.is_empty()
            {
                layers.insert(layer.id, layer);
                pieces.push((piece, curves));
            }
        }
        let mut drawings = Vec::new();
        let mut shown_notes = Vec::new();
        for drawing in plan.drawings() {
            let Some(layer) = visible(plan, drawing.layer) else {
                continue;
            };
            if let DrawingShape::Note(note) = &drawing.shape {
                if notes != PlanNotes::LeftOut {
                    shown_notes.push((drawing.id, note));
                }
            } else {
                layers.insert(layer.id, layer);
                drawings.push(drawing.as_ref());
            }
        }
        let curves = pieces.iter().flat_map(|(_, curves)| curves);
        let extent = curves
            .map(Curve::bounds)
            .chain(drawings.iter().map(|drawing| drawing.shape.bounds()))
            .chain(shown_notes.iter().map(|(_, note)| Bounds::at(note.at)))
            .reduce(Bounds::union)?;
        Some(Self {
            pieces,
            drawings,
            notes: shown_notes,
            layers,
            extent,
        })
    }

    /// The extent of everything on a plan of this scale, where small text is larger than on the
    /// layout.
    pub(crate) fn bounds(&self, scale: Scale) -> Bounds {
        let drawings = self.drawings.iter();
        let bounds = drawings.map(|drawing| readable(&drawing.shape, scale).bounds());
        bounds.fold(self.extent, Bounds::union)
    }

    /// The words that stand on the plan, each text on one line.
    pub(crate) fn words(&self) -> Vec<String> {
        let texts = self.drawings.iter().filter_map(|drawing| {
            let DrawingShape::Text(label) = &drawing.shape else {
                return None;
            };
            Some(label.lines().collect::<Vec<_>>().join(" "))
        });
        texts.collect()
    }
}

fn visible(plan: &TrackPlan, layer: ObjectId) -> Option<&Layer> {
    plan.layer(layer).filter(|layer| layer.is_visible)
}
