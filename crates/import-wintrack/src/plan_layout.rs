// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A plan in the terms of the port.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportError;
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
use spwk_shared_kernel::api::Length;
use spwk_track::api::Cover;
use spwk_track::api::DrawingShape;
use spwk_track::api::ImportedAs;
use spwk_track::api::Marker;
use spwk_track::api::TrackBed;
use spwk_track::api::is_height;

use crate::heights;
use crate::joints::Joints;
use crate::learnt_ends::LearntEnds;
use crate::learnt_ends::placed_at;
use crate::learnt_ends::seen_from;
use crate::own_drawing::OwnDrawing;
use crate::plan::ArticleNumber;
use crate::plan::PlacedObject;
use crate::plan::Plan;
use crate::suggestion;

/// The largest gap in millimetres at a joint that is not told, since the other ends of an article
/// come from its neighbours.
const TOLD_GAP: f64 = 1.5;

/// The most points and bytes of text that the drawings of a plan have in all their places.
const MOST_DRAWN: usize = 1_000_000;

/// The own articles of a plan by their number; `None` where the drawing is not understood.
type OwnDrawings = BTreeMap<ArticleNumber, Option<OwnDrawing>>;

/// Turns a plan into a layout.
///
/// # Errors
///
/// [`ImportError::TooLarge`] if its drawings have too many points and too much text.
pub(crate) fn layout(plan: &Plan) -> Result<ImportedLayout, ImportError> {
    let own = plan.own_articles.iter();
    let own: OwnDrawings = own
        .map(|(number, article)| (*number, OwnDrawing::read(&article.drawing)))
        .collect();
    if drawn(plan, &own) > MOST_DRAWN {
        return Err(ImportError::TooLarge);
    }
    let mut joints = Joints::certain(&plan.objects);
    let learnt = LearntEnds::of(plan, &joints);
    let objects = plan.objects.iter();
    let ends = objects.map(|object| ends(object, own.get(&object.article), &learnt));
    let mut ends: Vec<_> = ends.collect();
    joints.join_nearest(&plan.objects, &ends);
    add_ends_of_neighbours(&mut ends, &joints);
    let used: BTreeSet<_> = plan.objects.iter().map(|object| object.layer).collect();
    let is_track = |object: &&PlacedObject| !object.neighbours.is_empty();
    let mut track = plan.objects.iter().filter(is_track);
    let mut made = PlanLayout {
        plan,
        own,
        labels: BTreeMap::new(),
        layer_numbers: used.iter().copied().zip(0..).collect(),
        layout: ImportedLayout {
            places: Places::Objects,
            layers: used
                .iter()
                .filter_map(|layer| imported_layer(plan, *layer))
                .collect(),
            problems: vec![LayoutProblem {
                line: None,
                kind: LayoutProblemKind::NoScale,
            }],
            ..ImportedLayout::default()
        },
        numbers: Vec::with_capacity(ends.len()),
        has_heights: track.any(PlacedObject::has_height),
    };
    for (number, (object, ends)) in plan.objects.iter().zip(&ends).enumerate() {
        made.add(number, object, ends);
    }
    made.add_joints(&joints, &ends);
    Ok(made.layout)
}

/// The points and bytes of text of all drawings of the plan, each counted in every place.
fn drawn(plan: &Plan, own: &OwnDrawings) -> usize {
    let things = plan.objects.iter();
    let things = things.filter(|object| object.neighbours.is_empty());
    let drawings = things.filter_map(|thing| own.get(&thing.article)?.as_ref());
    drawings
        .map(OwnDrawing::size)
        .fold(0, usize::saturating_add)
}

fn imported_layer(plan: &Plan, layer: usize) -> Option<ImportedLayer> {
    let layer = plan.layers.get(layer)?;
    let name = layer.name.chars().filter(|letter| !letter.is_control());
    Some(ImportedLayer {
        name: name.collect::<String>().trim().to_owned(),
        is_visible: layer.is_visible,
        is_locked: false,
        is_module: false,
        colour: None,
    })
}

/// The ends of an object as far as the plan reveals them, looking away from it.
fn ends(
    object: &PlacedObject,
    own: Option<&Option<OwnDrawing>>,
    learnt: &LearntEnds,
) -> Vec<Option<Pose>> {
    let placement = placed_at(object.anchor);
    let anchor = object.anchor_end;
    let seen = |end: usize| {
        if end == anchor {
            return Some(Pose::default().reversed());
        }
        match own {
            Some(Some(OwnDrawing::FlexTrack { far_end })) if end + anchor == 1 => {
                Some(if anchor == 0 {
                    *far_end
                } else {
                    seen_from(*far_end)
                })
            }
            _ => learnt.end(object.article, anchor, end),
        }
    };
    let ends = (0..object.neighbours.len()).map(seen);
    ends.map(|end| end.map(|end| placement.pose(end))).collect()
}

/// Gives an end without a place that of the end which it is joined to.
fn add_ends_of_neighbours(ends: &mut [Vec<Option<Pose>>], joints: &Joints) {
    let known = ends.to_vec();
    for (piece, ends) in ends.iter_mut().enumerate() {
        for (end, place) in ends
            .iter_mut()
            .enumerate()
            .filter(|(_, place)| place.is_none())
        {
            let partner = joints.partner(ImportedEnd { piece, end });
            let partner = partner.and_then(|other| *known.get(other.piece)?.get(other.end)?);
            *place = partner.map(Pose::reversed);
        }
    }
}

/// A layout in the making.
struct PlanLayout<'a> {
    plan: &'a Plan,
    own: OwnDrawings,
    /// What each article is called, shared by its places.
    labels: BTreeMap<ArticleNumber, Arc<ImportedAs>>,
    /// The number of each layer among those that are taken over.
    layer_numbers: BTreeMap<usize, usize>,
    layout: ImportedLayout,
    /// For each object and each of its ends the end of the imported piece.
    numbers: Vec<Vec<Option<ImportedEnd>>>,
    /// Whether any track is lifted, so that the heights of all of it count.
    has_heights: bool,
}

impl PlanLayout<'_> {
    fn add(&mut self, number: usize, object: &PlacedObject, ends: &[Option<Pose>]) {
        let line = number + 1;
        let layer = self.layer_numbers.get(&object.layer).copied();
        let layer = layer.unwrap_or_default();
        if ends.is_empty() {
            if object.has_height() {
                self.leave_out(LeftOut::Heights);
            }
            self.numbers.push(Vec::new());
            self.add_drawing(line, layer, object);
            return;
        }

        let own = self.plan.own_articles.get(&object.article);
        let label = self.labels.entry(object.article);
        let label = Arc::clone(label.or_insert_with(|| suggestion::label(object.article, own)));
        let known: Vec<_> = ends.iter().copied().flatten().collect();
        let missing = ends.len() - known.len();
        let piece = self.layout.pieces.len();
        let mut next = 0..;
        let numbers = ends.iter().map(|end| {
            let _known = end.as_ref()?;
            Some(ImportedEnd {
                piece,
                end: next.next()?,
            })
        });
        self.numbers.push(numbers.collect());
        let mut heights = if self.has_heights {
            heights::of_ends(object, ends)
        } else {
            BTreeMap::new()
        };
        for _senseless in heights.extract_if(.., |_, height| !is_height(*height)) {
            self.leave_out(LeftOut::Heights);
        }
        self.layout.pieces.push(ImportedPiece {
            line,
            label: Some(label),
            suggestion: suggestion::suggestion(object.article, own),
            scale: None,
            shape: if missing == 0 {
                ImportedShape::Ends(known)
            } else {
                ImportedShape::SomeEnds { known, missing }
            },
            layer,
            heights,
            bed: TrackBed {
                cover: if object.is_hidden {
                    Cover::Hidden
                } else {
                    Cover::Open
                },
                ..TrackBed::default()
            },
        });
    }

    fn add_drawing(&mut self, line: usize, layer: usize, object: &PlacedObject) {
        let Some(own) = self.own.get(&object.article) else {
            // The file names it by its number alone.
            let marker = DrawingShape::Marker(Marker {
                at: object.anchor.position,
                imported_as: suggestion::label(object.article, None),
            });
            self.layout.drawings.push(ImportedDrawing {
                line,
                layer,
                drawing: marker.into(),
            });
            return;
        };
        let shapes = own.as_ref().map(OwnDrawing::shapes);
        let Some(shapes) = shapes else {
            self.tell(Some(line), LayoutProblemKind::Damaged);
            return;
        };
        let shapes = shapes.into_iter();
        let shapes = shapes.map(|shape| shape.placed(placed_at(object.anchor)));
        let (seen, unseen): (Vec<_>, Vec<_>) = shapes.partition(DrawingShape::is_valid);
        if seen.is_empty() || !unseen.is_empty() {
            self.leave_out(LeftOut::Drawings);
        }
        for shape in seen {
            if matches!(shape, DrawingShape::Text(_)) {
                self.leave_out(LeftOut::TextLook);
            }
            self.layout.drawings.push(ImportedDrawing {
                line,
                layer,
                drawing: shape.into(),
            });
        }
    }

    fn add_joints(&mut self, joints: &Joints, ends: &[Vec<Option<Pose>>]) {
        for (piece, object) in self.plan.objects.iter().enumerate() {
            for (end, neighbour) in object.neighbours.iter().enumerate() {
                if neighbour.is_none() {
                    continue;
                }
                let end = ImportedEnd { piece, end };
                let line = Some(piece + 1);
                let Some(partner) = joints.partner(end) else {
                    self.tell(line, LayoutProblemKind::LooseEnd);
                    continue;
                };
                if partner < end {
                    continue;
                }
                let place = |end: ImportedEnd| *ends.get(end.piece)?.get(end.end)?;
                let number = |end: ImportedEnd| *self.numbers.get(end.piece)?.get(end.end)?;
                let gap = place(end).zip(place(partner));
                let gap = gap.map(|(one, other)| one.position.distance(other.position));
                let joint = number(end).zip(number(partner));
                if let Some(ends) = joint {
                    heights::level(&mut self.layout.pieces, ends.into());
                    self.layout.joints.push(ImportedJoint::new(ends.into()));
                }
                if let Some(gap) = gap.filter(|gap| *gap > TOLD_GAP) {
                    let gap = Length::from_millimetres(gap);
                    self.tell(line, LayoutProblemKind::Gap(gap));
                }
            }
        }
    }

    fn tell(&mut self, line: Option<usize>, kind: LayoutProblemKind) {
        self.layout.problems.push(LayoutProblem { line, kind });
    }

    fn leave_out(&mut self, kind: LeftOut) {
        *self.layout.left_out.entry(kind).or_default() += 1;
    }
}
