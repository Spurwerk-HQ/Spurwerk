// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The check of endpoints without a connection (R-CHK-5).

use glam::DVec2;
use spwk_catalogue::api::Measures;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;

use crate::finding::Finding;
use crate::finding::Severity;
use crate::report::Report;
use crate::rule::CheckRule;

const ID: ComponentId = ComponentId::new("check-loose-ends");

/// Within this share of the gauge, two ends are meant to be connected.
const GAP_PER_GAUGE: f64 = 0.5;

/// The widest gap of a Project without a gauge.
const DEFAULT_GAP: Length = Length::from_millimetres(5.0);

/// Finds every endpoint that nothing is connected to, and those that nearly meet another one.
#[derive(Clone, Copy, Debug, Default)]
pub struct LooseEnds;

/// An endpoint without a connection.
#[derive(Clone, Copy, Debug)]
struct End {
    piece: ObjectId,
    place: DVec2,
}

impl CheckRule for LooseEnds {
    fn descriptor(&self) -> ComponentDescriptor {
        ComponentDescriptor {
            id: ID,
            name: MessageId::new("check-loose-ends-name"),
            description: MessageId::new("check-loose-ends-description"),
            extension_point: ExtensionPoint::CheckRule,
            origin: Origin::BuiltIn,
        }
    }

    fn check(&self, project: &Project, report: &mut Report<'_>) {
        let ends = project.track().open_endpoints().map(|(end, pose)| End {
            piece: end.piece,
            place: pose.position,
        });
        let ends: Vec<_> = ends.collect();
        let gauge = project.settings().gauge();
        let widest = gauge.map_or(DEFAULT_GAP, |gauge| {
            Length::from_millimetres(gauge.millimetres() * GAP_PER_GAUGE)
        });
        let gaps = gaps(&ends, widest.millimetres());
        let mut is_near = vec![false; ends.len()];
        for (one, other, gap) in gaps {
            for index in [one, other] {
                if let Some(is_near) = is_near.get_mut(index) {
                    *is_near = true;
                }
            }
            let (Some(one), Some(other)) = (ends.get(one), ends.get(other)) else {
                continue;
            };
            report.add(Finding {
                rule: ID,
                severity: Severity::Warning,
                message: MessageId::new("finding-gap"),
                lengths: vec![("gap", Length::from_millimetres(gap))],
                piece: one.piece,
                other: Some(other.piece),
                place: one.place.midpoint(other.place),
            });
        }
        let lonely = ends.iter().zip(is_near).filter(|(_, is_near)| !is_near);
        let lonely = lonely.filter(|(end, _)| !has_spare_exits(project, end.piece));
        for (end, _) in lonely {
            report.add(Finding {
                rule: ID,
                severity: Severity::Note,
                message: MessageId::new("finding-loose-end"),
                lengths: Vec::new(),
                piece: end.piece,
                other: None,
                place: end.place,
            });
        }
    }
}

/// Whether the piece is a turntable or a transfer table, of whose exits few layouts use all.
fn has_spare_exits(project: &Project, piece: ObjectId) -> bool {
    let piece = project.track().piece(piece);
    let article = piece.and_then(|piece| project.article(piece.source.article()?));
    let Some(ArticleUse::Embedded(article)) = article else {
        return false;
    };
    matches!(
        article.track.measures,
        Measures::Turntable { .. } | Measures::TransferTable { .. }
    )
}

/// The pairs of `ends` of different pieces that lie at most `widest` apart, with their distance.
fn gaps(ends: &[End], widest: f64) -> Vec<(usize, usize, f64)> {
    let mut order: Vec<_> = ends.iter().enumerate().collect();
    order.sort_by(|(_, one), (_, other)| one.place.x.total_cmp(&other.place.x));
    let mut gaps = Vec::new();
    for (rank, (index, end)) in order.iter().enumerate() {
        let later = order.iter().skip(rank.saturating_add(1));
        let near = later.take_while(|(_, other)| other.place.x - end.place.x <= widest);
        for (other_index, other) in near {
            let gap = end.place.distance(other.place);
            if gap <= widest && end.piece != other.piece {
                gaps.push((*index.min(other_index), *index.max(other_index), gap));
            }
        }
    }
    gaps.sort_by_key(|(one, other, _)| (*one, *other));
    gaps
}
