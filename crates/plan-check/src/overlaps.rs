// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The check of track that lies on other track (R-CHK-5).

use std::cell::Cell;

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::crossings_while;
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

/// The work of one run at most, in units of about a nanosecond. A plan of 10,000 ordinary pieces
/// takes a small part of it.
const MOST_WORK: u64 = 10_000 * MILLION;

const MILLION: u64 = 1_000_000;

/// The work of comparing the bounds of two pieces or curves.
const BOUNDS: u64 = 1;

/// Finds pairs of pieces that lie on each other other than where they follow each other.
#[derive(Clone, Copy, Debug, Default)]
pub struct Overlaps;

/// A piece with what the search needs of it.
#[derive(Debug)]
struct Track {
    piece: ObjectId,
    layer: ObjectId,
    /// The centre lines with their bounds.
    curves: Vec<(Curve, Bounds)>,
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
        search(project, reach, MOST_WORK, report);
    }
}

/// Reports the overlaps within `reach` that `work` suffices for, and the place where it ended if it
/// does not suffice for all.
fn search(project: &Project, reach: f64, work: u64, report: &mut Report<'_>) {
    let pieces = project.track().pieces();
    let pieces = pieces.take_while(|_| !report.is_outdated());
    let mut tracks: Vec<_> = pieces.filter_map(|piece| Track::of(piece, reach)).collect();
    tracks.sort_by(|one, other| {
        let (one, other) = (one.bounds.least(), other.bounds.least());
        one.x.total_cmp(&other.x)
    });
    let effort = Effort {
        reach,
        left: Cell::new(work),
        report,
    };
    let mut found = Vec::new();
    let mut end = None;
    for (rank, one) in tracks.iter().enumerate() {
        let right = one.bounds.greatest().x;
        let later = tracks.iter().skip(rank.saturating_add(1));
        let near = later
            .take_while(|other| other.bounds.least().x <= right)
            .take_while(|_| effort.suffices_for(BOUNDS));
        for other in near.filter(|other| other.bounds.meets(one.bounds)) {
            if let Some(place) = one.overlap(other, &effort) {
                found.push(finding(one, other, place));
            }
            if found.len() > Report::MOST_FINDINGS {
                break;
            }
        }
        if effort.is_over() {
            end = Some(one);
            break;
        }
        if found.len() > Report::MOST_FINDINGS {
            break;
        }
    }
    if report.is_outdated() {
        return;
    }
    found.sort_by_key(|finding| (finding.piece, finding.other));
    for finding in found.into_iter().chain(end.map(incomplete)) {
        report.add(finding);
    }
}

/// What a run may still do.
struct Effort<'a> {
    reach: f64,
    left: Cell<u64>,
    report: &'a Report<'a>,
}

impl Effort<'_> {
    /// Takes `work` off what is left; `false` if that is too little or the run is outdated.
    fn suffices_for(&self, work: u64) -> bool {
        let left = self.left.get().saturating_sub(work);
        self.left.set(left);
        left > 0 && !self.report.is_outdated()
    }

    const fn is_over(&self) -> bool {
        self.left.get() == 0
    }
}

impl Track {
    /// The track of `piece`, or `None` if its shape is not known.
    fn of(piece: &Piece, reach: f64) -> Option<Self> {
        let curves = piece.curves().into_iter();
        let curves: Vec<_> = curves.map(|curve| (curve, curve.bounds())).collect();
        let bounds = curves.iter().map(|(_, bounds)| *bounds);
        let bounds = bounds.reduce(Bounds::union)?;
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
    fn overlap(&self, other: &Self, effort: &Effort<'_>) -> Option<DVec2> {
        let is_first_shorter = self.length <= other.length;
        let (short, long) = if is_first_shorter {
            (self, other)
        } else {
            (other, self)
        };
        let crossing = short.crossing(long, effort);
        crossing.or_else(|| short.closest(long, effort))
    }

    /// Where the two cross other than where they follow each other.
    fn crossing(&self, other: &Self, effort: &Effort<'_>) -> Option<DVec2> {
        let pairs = self
            .curves
            .iter()
            .flat_map(|one| other.curves.iter().map(move |other| (one, other)))
            .take_while(|_| effort.suffices_for(BOUNDS))
            .filter(|((_, one), (_, other))| one.meets(*other));
        let mut crossed = pairs
            .flat_map(|((one, _), (other, _))| {
                crossings_while(one, other, |work| effort.suffices_for(work))
            })
            .map(|crossing| crossing.position);
        crossed.find(|place| !self.follows(other, [*place; 2], effort.reach))
    }

    /// Where the two are closest, if that is within reach and not where they follow each other.
    fn closest(&self, other: &Self, effort: &Effort<'_>) -> Option<DVec2> {
        let reach = effort.reach;
        let area = other.bounds.grown(reach / 2.0);
        let curves = self.curves.iter();
        let places = curves.flat_map(|(curve, _)| places(curve, reach, effort));
        let closest = places
            .filter(|place| area.contains(*place))
            .filter_map(|here| {
                let near = other
                    .curves
                    .iter()
                    .take_while(|(curve, _)| effort.suffices_for(curve.work_of_nearest()))
                    .map(|(curve, _)| curve.nearest(here).pose.position);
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

/// Places along `curve` at most `step` apart as far as [`MOST_PLACES`] and `effort` allow, both ends
/// included.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the number of steps is positive and at most MOST_PLACES"
)]
fn places<'a>(
    curve: &'a Curve,
    step: f64,
    effort: &'a Effort<'_>,
) -> impl Iterator<Item = DVec2> + 'a {
    let length = curve.length().millimetres();
    let steps = (length / step).ceil().clamp(1.0, MOST_PLACES.into()) as u32;
    let work = curve.work_of_place();
    let indices = (0..=steps).take_while(move |_| effort.suffices_for(work));
    indices.map(move |index| {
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

/// Says that the run ended at `track` before it had looked at everything.
fn incomplete(track: &Track) -> Finding {
    Finding {
        rule: ID,
        severity: Severity::Note,
        message: MessageId::new("finding-incomplete"),
        lengths: Vec::new(),
        piece: track.piece,
        other: None,
        place: track.bounds.centre(),
    }
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Pose;
    use spwk_geometry::api::Side;
    use spwk_project::api::Command;
    use spwk_project::api::Editor;
    use spwk_shared_kernel::api::Angle;

    use super::*;

    const REACH: f64 = 8.0;

    /// Straights of a metre beside each other, just out of reach, and one that crosses the first.
    fn project() -> Project {
        let mut editor = Editor::new(Project::default());
        let layer = editor.project().track().layers()[0].id;
        let line = |from, to| Curve::between(from, to).unwrap();
        let beside = (0..20).map(|rank| {
            let y = f64::from(rank) * REACH;
            line(DVec2::new(0.0, y), DVec2::new(1_000.0, y))
        });
        let across = line(DVec2::new(-1.0, -50.0), DVec2::new(20.0, 0.0));
        for curve in beside.chain([across]) {
            let curves = vec![curve];
            editor
                .execute(Command::PlaceFree { curves, layer })
                .unwrap();
        }
        editor.project().clone()
    }

    fn found(work: u64) -> Vec<MessageId> {
        let mut report = Report::new(&|| false);
        search(&project(), REACH, work, &mut report);
        let findings = report.into_findings();
        findings.iter().map(|finding| finding.message).collect()
    }

    #[test]
    fn a_run_ends_with_its_work_and_says_so() {
        let overlap = MessageId::new("finding-overlap");
        let incomplete = MessageId::new("finding-incomplete");
        assert_eq!(found(MOST_WORK), [overlap]);
        assert_eq!(found(MILLION), [overlap, incomplete]);
        assert_eq!(found(0), [incomplete]);
    }

    #[test]
    fn two_long_curves_take_as_much_work_as_they_have_parts() {
        let mut editor = Editor::new(Project::default());
        let layer = editor.project().track().layers()[0].id;
        for x in [0.0, 50.0] {
            let start = Pose::new(DVec2::new(x, 0.0), Angle::ZERO);
            let radius = Length::from_millimetres(1e5);
            let turn = Angle::from_radians(6.0);
            let curves = vec![Curve::arc(start, radius, Side::Left, turn).unwrap()];
            editor
                .execute(Command::PlaceFree { curves, layer })
                .unwrap();
        }
        let mut report = Report::new(&|| false);
        search(editor.project(), REACH, MILLION, &mut report);
        let findings = report.into_findings();
        let found: Vec<_> = findings.iter().map(|finding| finding.message).collect();
        assert_eq!(found, [MessageId::new("finding-incomplete")]);
    }
}
