// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The check of the smallest radius (R-CHK-1).

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Shape;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;

use crate::finding::Finding;
use crate::finding::Severity;
use crate::report::Report;
use crate::rule::CheckRule;

const ID: ComponentId = ComponentId::new("check-minimum-radius");

/// How far a radius may be below the limit, because of rounding.
const TOLERANCE: Length = Length::from_millimetres(1e-6);

/// At how many places a curve of changing radius is looked at.
const PLACES: u32 = 32;

/// Finds every piece with a radius below the minimum of the Project.
#[derive(Clone, Copy, Debug, Default)]
pub struct MinimumRadius;

impl CheckRule for MinimumRadius {
    fn descriptor(&self) -> ComponentDescriptor {
        ComponentDescriptor {
            id: ID,
            name: MessageId::new("check-minimum-radius-name"),
            description: MessageId::new("check-minimum-radius-description"),
            extension_point: ExtensionPoint::CheckRule,
            origin: Origin::BuiltIn,
        }
    }

    fn check(&self, project: &Project, report: &mut Report<'_>) {
        let Some(minimum) = project.settings().minimum_radius() else {
            return;
        };
        for piece in project.track().pieces() {
            let radii = piece.curves().into_iter().filter_map(|curve| {
                let radius = curve.tightest().radius()?;
                Some((radius, curve))
            });
            let tightest = radii.min_by(|(one, _), (other, _)| one.total_cmp(other));
            let Some((radius, curve)) = tightest else {
                continue;
            };
            if radius + TOLERANCE < minimum {
                report.add(Finding {
                    rule: ID,
                    severity: Severity::Error,
                    message: MessageId::new("finding-radius"),
                    lengths: vec![("radius", radius), ("minimum", minimum)],
                    piece: piece.id,
                    other: None,
                    place: tightest_place(&curve),
                });
            }
        }
    }
}

/// Where `curve` is tightest; an arc, which is so everywhere, in its middle.
fn tightest_place(curve: &Curve) -> DVec2 {
    let length = curve.length().millimetres();
    let at = |share: f64| Length::from_millimetres(length * share);
    if matches!(curve.shape(), Shape::Arc { .. }) {
        return curve.pose_at(at(0.5)).position;
    }
    let places = (0..=PLACES).map(|place| at(f64::from(place) / f64::from(PLACES)));
    let curvature = |along: Length| curve.curvature_at(along).radians_per_millimetre().abs();
    let tightest = places.max_by(|one, other| curvature(*one).total_cmp(&curvature(*other)));
    curve.pose_at(tightest.unwrap_or(Length::ZERO)).position
}
