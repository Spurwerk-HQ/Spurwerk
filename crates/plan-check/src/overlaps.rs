// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The check of track that lies on other track (R-CHK-5).

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::crossings;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Piece;

use crate::finding::Finding;
use crate::finding::Severity;
use crate::report::Report;
use crate::rule::CheckRule;

const ID: ComponentId = ComponentId::new("check-overlaps");

/// Centre lines closer than this share of the gauge lie on each other.
const REACH_PER_GAUGE: f64 = 0.5;

/// How close centre lines may come in a Project without a gauge.
const DEFAULT_REACH: Length = Length::from_millimetres(5.0);

/// Within this many times the reach of an endpoint, a piece is at its end, where the pieces that
/// follow each other come close.
const END_PER_REACH: f64 = 2.0;

/// Finds pairs of pieces that lie on each other other than where they follow each other.
#[derive(Clone, Copy, Debug, Default)]
pub struct Overlaps;

/// A piece with what the search needs of it.
#[derive(Debug)]
struct Track {
    piece: ObjectId,
    layer: ObjectId,
    curves: Vec<Curve>,
    ends: Vec<DVec2>,
    /// The bounds of its centre lines, grown by half the reach.
    bounds: Bounds,
}

impl CheckRule for Overlaps {
    fn descriptor(&self) -> ComponentDescriptor {
        ComponentDescriptor {
            id: ID,
            name: MessageId::new("check-overlaps-name"),
            description: MessageId::new("check-overlaps-description"),
            extension_point: ExtensionPoint::CheckRule,
            origin: Origin::BuiltIn,
        }
    }

    fn check(&self, project: &Project, report: &mut Report<'_>) {
        let gauge = project.settings().gauge();
        let reach = gauge.map_or(DEFAULT_REACH.millimetres(), |gauge| {
            gauge.millimetres() * REACH_PER_GAUGE
        });
        let pieces = project.track().pieces();
        let mut tracks: Vec<_> = pieces.filter_map(|piece| Track::of(piece, reach)).collect();
        tracks.sort_by(|one, other| {
            let (one, other) = (one.bounds.least(), other.bounds.least());
            one.x.total_cmp(&other.x)
        });
        let mut found = Vec::new();
        for (rank, one) in tracks.iter().enumerate() {
            if report.is_outdated() {
                return;
            }
            let right = one.bounds.greatest().x;
            let later = tracks.iter().skip(rank.saturating_add(1));
            let near = later.take_while(|other| other.bounds.least().x <= right);
            for other in near.filter(|other| other.bounds.meets(one.bounds)) {
                if let Some(place) = one.overlap(other, reach) {
                    found.push(finding(one, other, place));
                }
            }
        }
        found.sort_by_key(|finding| (finding.piece, finding.other));
        for finding in found {
            report.add(finding);
        }
    }
}

impl Track {
    /// The track of `piece`, or `None` if its shape is not known.
    fn of(piece: &Piece, reach: f64) -> Option<Self> {
        let curves = piece.curves();
        let bounds = curves.iter().map(Curve::bounds).reduce(Bounds::union)?;
        Some(Self {
            piece: piece.id,
            layer: piece.layer,
            ends: piece.endpoints().map(|(_, pose)| pose.position).collect(),
            curves,
            bounds: bounds.grown(reach / 2.0),
        })
    }

    /// Where the two lie on each other: where they cross, or else where they are closest.
    fn overlap(&self, other: &Self, reach: f64) -> Option<DVec2> {
        let area = other.bounds.grown(reach / 2.0);
        let end = reach * END_PER_REACH;
        let follow =
            |here: DVec2, there: DVec2| self.is_at_end(here, end) && other.is_at_end(there, end);
        let places = self.curves.iter().flat_map(|curve| places(curve, reach));
        let closest = places
            .filter(|place| area.contains(*place))
            .filter_map(|here| {
                let near = other
                    .curves
                    .iter()
                    .map(|curve| curve.nearest(here).pose.position);
                let there = near.min_by(|one, other| {
                    let distance = |there: DVec2| here.distance_squared(there);
                    distance(*one).total_cmp(&distance(*other))
                })?;
                let distance = here.distance(there);
                let is_overlap = distance < reach && !follow(here, there);
                is_overlap.then(|| (distance, here.midpoint(there)))
            })
            .min_by(|(one, _), (other, _)| one.total_cmp(other))?;
        let pairs = self
            .curves
            .iter()
            .flat_map(|one| other.curves.iter().map(move |other| (one, other)));
        let mut crossed = pairs
            .flat_map(|(one, other)| crossings(one, other))
            .map(|crossing| crossing.position);
        let crossing = crossed.find(|place| !follow(*place, *place));
        Some(crossing.unwrap_or(closest.1))
    }

    fn is_at_end(&self, place: DVec2, margin: f64) -> bool {
        self.ends.iter().any(|end| end.distance(place) <= margin)
    }
}

/// Places along `curve` at most `step` apart, both ends included.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the number of steps is positive and far below the limit of u32"
)]
fn places(curve: &Curve, step: f64) -> impl Iterator<Item = DVec2> + '_ {
    let length = curve.length().millimetres();
    let steps = (length / step).ceil().max(1.0) as u32;
    (0..=steps).map(move |index| {
        let along = length * f64::from(index) / f64::from(steps);
        curve.pose_at(Length::from_millimetres(along)).position
    })
}

fn finding(one: &Track, other: &Track, place: DVec2) -> Finding {
    // Layers often stand for levels until track has heights.
    let (severity, message) = if one.layer == other.layer {
        (Severity::Warning, MessageId::new("finding-overlap"))
    } else {
        (Severity::Note, MessageId::new("finding-overlap-layers"))
    };
    Finding {
        rule: ID,
        severity,
        message,
        lengths: Vec::new(),
        piece: one.piece.min(other.piece),
        other: Some(one.piece.max(other.piece)),
        place,
    }
}
