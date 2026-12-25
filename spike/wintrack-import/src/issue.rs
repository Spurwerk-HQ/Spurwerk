// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::layout::{self, Content, Endpoint, EndpointRef, Item};
use crate::plan::{ObjectNumber, Plan};

/// Largest gap at a joint in millimetres that is not reported.
const JOINT_TOLERANCE: f64 = 1.5;
/// Largest height difference at a joint in millimetres that is not reported; plans store whole
/// millimetres and grades in whole per mille.
const HEIGHT_TOLERANCE: f64 = 1.5;

/// Something the import could not resolve or found inconsistent.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Issue {
    /// A library object can only be placed, because the plan holds neither its name nor its shape.
    UnknownLibraryObject(ObjectNumber),
    /// The drawing instructions are unknown.
    UnknownDrawing(ObjectNumber),
    /// The position of a connected or open endpoint is unknown.
    UnresolvedEndpoint(EndpointRef),
    /// The connected object does not connect back exactly once.
    AmbiguousJoint(EndpointRef),
    /// The connected endpoints lie apart.
    JointGap {
        /// The endpoint with the lower object number.
        at: EndpointRef,
        /// Distance in millimetres.
        distance: f64,
    },
    /// The connected endpoints differ in height.
    HeightStep {
        /// The endpoint with the lower object number.
        at: EndpointRef,
        /// Height difference in millimetres, always positive.
        step: f64,
    },
}

/// Lists what is unresolved or inconsistent at one item.
pub(crate) fn find_issues(item: &Item, plan: &Plan, items: &[Item]) -> Vec<Issue> {
    match &item.content {
        Content::Drawing(_) => Vec::new(),
        Content::UnknownDrawing(_) => vec![Issue::UnknownDrawing(item.number)],
        Content::LibraryObject => vec![Issue::UnknownLibraryObject(item.number)],
        Content::Track(endpoints) => {
            let connections = plan
                .object(item.number)
                .map(|object| object.connections.as_slice());
            endpoints
                .iter()
                .zip(connections.unwrap_or_default())
                .enumerate()
                .flat_map(|(index, (endpoint, connection))| {
                    let at = EndpointRef {
                        object: item.number,
                        endpoint: index,
                    };
                    endpoint_issues(at, endpoint, connection.is_some(), items)
                })
                .collect()
        }
    }
}

fn endpoint_issues(
    at: EndpointRef,
    endpoint: &Endpoint,
    is_connected: bool,
    items: &[Item],
) -> Vec<Issue> {
    let mut issues = Vec::new();
    if endpoint.pose.is_none() {
        issues.push(Issue::UnresolvedEndpoint(at));
    }
    let Some(joined_to) = endpoint.joined_to else {
        if is_connected {
            issues.push(Issue::AmbiguousJoint(at));
        }
        return issues;
    };
    // Every joint is seen from both sides; one report is enough.
    if joined_to.object < at.object {
        return issues;
    }
    let Some(other) = layout::find_endpoint(items, joined_to) else {
        return issues;
    };
    if let (Some(here), Some(there)) = (endpoint.pose, other.pose) {
        let distance = here.distance(there);
        if distance > JOINT_TOLERANCE {
            issues.push(Issue::JointGap { at, distance });
        }
    }
    if let (Some(here), Some(there)) = (endpoint.height, other.height) {
        let step = (here - there).abs();
        if step > HEIGHT_TOLERANCE {
            issues.push(Issue::HeightStep { at, step });
        }
    }
    issues
}
