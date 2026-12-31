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

/// At how many places a curve is compared with others at most. The distance between them grows on a
/// curve longer than that many times the reach.
const MOST_PLACES: u32 = 10_000;

/// Finds pairs of pieces that lie on each other other than where they follow each other.
#[derive(Clone, Copy, Debug, Default)]
pub struct Overlaps;

/// A piece with what the search needs of it.
#[derive(Debug)]
struct Track {
    piece: ObjectId,
    layer: ObjectId,
    curves: Vec<Curve>,
    length: Length,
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
        'all: for (rank, one) in tracks.iter().enumerate() {
            if report.is_outdated() {
                return;
            }
            let right = one.bounds.greatest().x;
            let later = tracks.iter().skip(rank.saturating_add(1));
            let near = later.take_while(|other| other.bounds.least().x <= right);
            for other in near.filter(|other| other.bounds.meets(one.bounds)) {
                if let Some(place) = one.overlap(other, reach, report) {
                    found.push(finding(one, other, place));
                }
                if found.len() > Report::MOST_FINDINGS {
                    break 'all;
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
            length: piece.length(),
            ends: piece.endpoints().map(|(_, pose)| pose.position).collect(),
            curves,
            bounds: bounds.grown(reach / 2.0),
        })
    }

    /// Where the two lie on each other: where they cross, or else where they are closest.
    fn overlap(&self, other: &Self, reach: f64, report: &Report<'_>) -> Option<DVec2> {
        let is_first_shorter = self.length <= other.length;
        let (short, long) = if is_first_shorter {
            (self, other)
        } else {
            (other, self)
        };
        let crossing = short.crossing(long, reach, report);
        crossing.or_else(|| short.closest(long, reach, report))
    }

    /// Where the two cross other than where they follow each other.
    fn crossing(&self, other: &Self, reach: f64, report: &Report<'_>) -> Option<DVec2> {
        let pairs = self
            .curves
            .iter()
            .flat_map(|one| other.curves.iter().map(move |other| (one, other)))
            .take_while(|_| !report.is_outdated());
        let mut crossed = pairs
            .flat_map(|(one, other)| crossings(one, other))
            .map(|crossing| crossing.position);
        crossed.find(|place| !self.follows(other, [*place; 2], reach))
    }

    /// Where the two are closest, if that is within reach and not where they follow each other.
    fn closest(&self, other: &Self, reach: f64, report: &Report<'_>) -> Option<DVec2> {
        let area = other.bounds.grown(reach / 2.0);
        let places = self.curves.iter().flat_map(|curve| places(curve, reach));
        let closest = places
            .take_while(|_| !report.is_outdated())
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
                let is_overlap = distance < reach && !self.follows(other, [here, there], reach);
                is_overlap.then(|| (distance, here.midpoint(there)))
            })
            .min_by(|(one, _), (other, _)| one.total_cmp(other))?;
        Some(closest.1)
    }

    /// Whether a place of this track and one of `other` are both at an end, where pieces that follow
    /// each other come close.
    fn follows(&self, other: &Self, [here, there]: [DVec2; 2], reach: f64) -> bool {
        let end = reach * END_PER_REACH;
        self.is_at_end(here, end) && other.is_at_end(there, end)
    }

    fn is_at_end(&self, place: DVec2, margin: f64) -> bool {
        self.ends.iter().any(|end| end.distance(place) <= margin)
    }
}

/// Places along `curve` at most `step` apart as far as [`MOST_PLACES`] allows, both ends included.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the number of steps is positive and at most MOST_PLACES"
)]
fn places(curve: &Curve, step: f64) -> impl Iterator<Item = DVec2> + '_ {
    let length = curve.length().millimetres();
    let steps = (length / step).ceil().clamp(1.0, MOST_PLACES.into()) as u32;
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
