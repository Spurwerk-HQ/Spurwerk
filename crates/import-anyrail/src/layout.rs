// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A plan in the terms of the port for layouts.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::ImportedJoint;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::shortened;
use spwk_track::api::Cover;
use spwk_track::api::Insulation;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;
use spwk_track::api::is_height;

use crate::budget::Budget;
use crate::drawing;
use crate::geometry;
use crate::geometry::End;
use crate::label;
use crate::part;
use crate::part::PartTrack;
use crate::plan::Plan;
use crate::plan::Thing;
use crate::plan::ThingKind;
use crate::scale;
use crate::schema::Name;
use crate::value::Node;
use crate::value::ObjectId;

/// The largest gap in millimetres at a joint that is not told.
const TOLD_GAP: f64 = 1.5;
/// The most corners of all drawings of a plan, since many parts may name the same figure.
const MOST_CORNERS: usize = 1_000_000;
/// The most characters of the name of a scale.
const LONGEST_SCALE: usize = 100;

/// The ends that a plan joins.
pub(crate) fn joined_ends(plan: Node<'_>) -> BTreeSet<ObjectId> {
    let joints = plan.objects(Name::Connections);
    let ends = joints.flat_map(|joint| [Name::Start, Name::End].map(|name| joint.object(name)));
    ends.flatten().map(|end| end.id).collect()
}

/// Turns a plan into a layout.
pub(crate) fn layout(node: Node<'_>) -> Result<ImportedLayout, ImportError> {
    let plan = Plan::new(node)?;
    let mut made = PlanLayout {
        layout: ImportedLayout {
            places: Places::Objects,
            layers: plan.layers,
            ..ImportedLayout::default()
        },
        joined: joined_ends(node),
        ends: BTreeMap::new(),
        scales: BTreeMap::new(),
        gauges: BTreeMap::new(),
        with_track: BTreeMap::new(),
        comparisons: Budget::new(PartTrack::MOST_COMPARISONS),
        corners: Budget::new(MOST_CORNERS),
    };
    let mut things: Vec<_> = plan.things.iter().collect();
    things.sort_by(|one, other| one.order().total_cmp(&other.order()));
    for thing in things {
        made.add(thing);
    }
    let mut seen = BTreeSet::new();
    let joints = node.objects(Name::Connections);
    for joint in joints.filter(|joint| seen.insert(joint.id)) {
        made.add_joint(joint);
    }
    Ok(made.finish(node))
}

/// A layout in the making.
struct PlanLayout {
    layout: ImportedLayout,
    joined: BTreeSet<ObjectId>,
    ends: BTreeMap<ObjectId, PlacedEnd>,
    /// How often each name of a scale occurs.
    scales: BTreeMap<String, usize>,
    /// How often each gauge occurs, by the bits of its millimetres.
    gauges: BTreeMap<u64, usize>,
    /// Whether the parts beside joints have track.
    with_track: BTreeMap<ObjectId, bool>,
    comparisons: Budget,
    corners: Budget,
}

/// An end of an imported piece.
#[derive(Clone, Copy, Debug)]
struct PlacedEnd {
    end: ImportedEnd,
    line: usize,
    pose: Pose,
    is_joined: bool,
}

impl PlanLayout {
    fn add(&mut self, thing: &Thing<'_>) {
        match &thing.kind {
            ThingKind::Track(part) => self.add_piece(thing, *part),
            ThingKind::Drawing(drawn) => {
                let drawn = drawing::draw(drawn, &mut self.corners);
                let drawings = drawn.drawings.into_iter().map(|drawing| ImportedDrawing {
                    line: thing.number,
                    layer: thing.layer,
                    drawing,
                });
                self.layout.drawings.extend(drawings);
                for kind in drawn.left_out {
                    self.leave_out(kind, 1);
                }
                if drawn.is_damaged {
                    self.tell(Some(thing.number), LayoutProblemKind::Damaged);
                }
            }
        }
    }

    fn add_piece(&mut self, thing: &Thing<'_>, part: Node<'_>) {
        let line = thing.number;
        let Some(track) = PartTrack::read(part, &self.joined, &mut self.comparisons) else {
            self.tell(Some(line), LayoutProblemKind::Damaged);
            return;
        };
        let first = part::first_line(part);
        let scale = first.map_or("", |line| line.text(Name::Scale));
        let scale = shortened(scale, LONGEST_SCALE);
        if !scale.is_empty() {
            *self.scales.entry(label::clean(scale)).or_default() += 1;
        }
        if let Some(gauge) = first.and_then(geometry::gauge) {
            *self
                .gauges
                .entry(gauge.millimetres().to_bits())
                .or_default() += 1;
        }
        if drawing::has_figures(part) {
            self.leave_out(LeftOut::TrackLook, 1);
        }
        self.leave_out(LeftOut::Controls, part.count(Name::DirectionMarks));
        // An insulated gap within a piece parts two blocks.
        self.leave_out(LeftOut::Controls, track.gaps);
        let piece = self.layout.pieces.len();
        for (number, end) in track.ends.iter().enumerate() {
            let place = PlacedEnd {
                end: ImportedEnd { piece, end: number },
                line,
                pose: end.pose,
                is_joined: false,
            };
            self.ends.insert(end.id, place);
        }
        let heights = self.heights(&track.ends);
        let shape = track.geometry.map_or_else(
            || {
                self.tell(Some(line), LayoutProblemKind::BrokenWays);
                ImportedShape::Ends(track.ends.iter().map(|end| end.pose).collect())
            },
            ImportedShape::Ways,
        );
        self.layout.pieces.push(ImportedPiece {
            line,
            label: label::of_part(part),
            suggestion: None,
            scale: scale::scale(scale),
            shape,
            layer: thing.layer,
            heights,
            bed: bed(part),
        });
    }

    fn heights(&mut self, ends: &[End]) -> BTreeMap<usize, Length> {
        let heights = ends.iter().map(|end| end.height).enumerate();
        let mut heights: BTreeMap<_, _> = heights.collect();
        let senseless = heights.extract_if(.., |_, height| !is_height(*height));
        let senseless = senseless.count();
        self.leave_out(LeftOut::Heights, senseless);
        heights
    }

    fn add_joint(&mut self, joint: Node<'_>) {
        let mut parts = [Name::StartPart, Name::EndPart]
            .map(|name| joint.object(name))
            .into_iter();
        // Parts without track, such as platforms, are joined to each other and to track as well.
        let mut has_track = |part: Node<'_>| {
            let known = self.with_track.entry(part.id);
            *known.or_insert_with(|| part::has_track(part))
        };
        if parts.any(|part| part.is_some_and(|part| !has_track(part))) {
            return;
        }
        let ids = [Name::Start, Name::End].map(|name| joint.object(name).map(|end| end.id));
        let ends = ids.map(|id| {
            let end = self.ends.get(&id?).copied();
            end.filter(|end| !end.is_joined)
        });
        let pair = match ends {
            [Some(one), Some(other)] if one.end != other.end => Some((one, other)),
            _other => None,
        };
        let Some((one, other)) = pair else {
            let line = ends.into_iter().flatten().next().map(|end| end.line);
            self.tell(line, LayoutProblemKind::LooseEnd);
            return;
        };
        for id in ids.into_iter().flatten() {
            if let Some(end) = self.ends.get_mut(&id) {
                end.is_joined = true;
            }
        }
        let mut made = ImportedJoint::new([one.end, other.end]);
        if joint.is_on(Name::Insulated) {
            made.insulation = Insulation::Both;
        }
        self.layout.joints.push(made);
        let gap = one.pose.position.distance(other.pose.position);
        if gap > TOLD_GAP {
            let gap = LayoutProblemKind::Gap(Length::from_millimetres(gap));
            self.tell(Some(one.line), gap);
        }
    }

    /// Adds what concerns the whole plan.
    fn finish(mut self, plan: Node<'_>) -> ImportedLayout {
        let scales = std::mem::take(&mut self.scales);
        if scales.is_empty() {
            self.tell(None, LayoutProblemKind::NoScale);
        }
        let mut most = 0;
        for (name, count) in scales {
            match scale::scale(&name) {
                Some(scale) if count > most => {
                    most = count;
                    self.layout.scale = Some(scale);
                }
                Some(_) => {}
                None => self.tell(None, LayoutProblemKind::UnknownScale(name)),
            }
        }
        let gauge = self.gauges.iter().max_by_key(|(_, count)| **count);
        self.layout.gauge =
            gauge.map(|(gauge, _)| Length::from_millimetres(f64::from_bits(*gauge)));
        self.leave_out(LeftOut::Controls, plan.count(Name::Sections));
        let notes = plan.object(Name::Notes);
        if notes.is_some_and(|notes| !notes.text(Name::Text).is_empty()) {
            self.leave_out(LeftOut::Attachments, 1);
        }
        self.leave_out(LeftOut::Room, 1);
        let mut heights = self.layout.pieces.iter().flat_map(|one| &one.heights);
        if heights.all(|(_, height)| *height == Length::ZERO) {
            for piece in &mut self.layout.pieces {
                piece.heights.clear();
            }
        }
        self.layout.problems.sort_by_key(|problem| problem.line);
        self.layout
    }

    fn tell(&mut self, line: Option<usize>, kind: LayoutProblemKind) {
        self.layout.problems.push(LayoutProblem { line, kind });
    }

    fn leave_out(&mut self, kind: LeftOut, count: usize) {
        if count > 0 {
            *self.layout.left_out.entry(kind).or_default() += count;
        }
    }
}

fn bed(part: Node<'_>) -> TrackBed {
    const NORMAL: i32 = 0;
    const HIDDEN: i32 = 1;
    let mut bed = TrackBed::default();
    match part.whole(Name::BuildStyle) {
        Some(NORMAL) => {}
        Some(HIDDEN) => bed.cover = Cover::Hidden,
        // The other styles are kinds of bridges.
        Some(_) => bed.support = Support::Bridge,
        None if part.is_on(Name::IsVisible) => {}
        None => bed.cover = Cover::Hidden,
    }
    bed
}
