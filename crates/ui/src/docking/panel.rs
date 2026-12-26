// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panels that the workspaces hold.

use spwk_shared_kernel::api::MessageId;

use crate::workspace::Workspace;

/// A view or a tool in a docking layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Panel {
    /// The plan of the layout.
    TrackPlan,
    /// The objects of the plan as a table.
    Objects,
    /// The values of the selection.
    Inspector,
    /// The diagram that turnouts, routes and signals are operated on.
    ControlPanel,
    /// The throttles.
    Throttles,
    /// The turnouts and other accessories by their address.
    Accessories,
    /// What the detectors report.
    Feedback,
    /// The messages on the connections.
    ProtocolMonitor,
    /// The parts that a layout needs.
    Parts,
    /// The documents for building a layout.
    Documents,
    /// The vehicles.
    RollingStock,
    /// The decoders and their settings.
    Decoders,
}

impl Panel {
    const ALL: [Self; 12] = [
        Self::TrackPlan,
        Self::Objects,
        Self::Inspector,
        Self::ControlPanel,
        Self::Throttles,
        Self::Accessories,
        Self::Feedback,
        Self::ProtocolMonitor,
        Self::Parts,
        Self::Documents,
        Self::RollingStock,
        Self::Decoders,
    ];

    /// The panel that settings call `id`.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|panel| panel.id() == id)
    }

    /// The name in the settings, which stays the same in every version.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::TrackPlan => "track-plan",
            Self::Objects => "objects",
            Self::Inspector => "inspector",
            Self::ControlPanel => "control-panel",
            Self::Throttles => "throttles",
            Self::Accessories => "accessories",
            Self::Feedback => "feedback",
            Self::ProtocolMonitor => "protocol-monitor",
            Self::Parts => "parts",
            Self::Documents => "documents",
            Self::RollingStock => "rolling-stock",
            Self::Decoders => "decoders",
        }
    }

    /// The title in the header of the panel.
    pub(crate) const fn title(self) -> MessageId {
        match self {
            Self::TrackPlan => MessageId::new("panel-track-plan"),
            Self::Objects => MessageId::new("panel-objects"),
            Self::Inspector => MessageId::new("panel-inspector"),
            Self::ControlPanel => MessageId::new("panel-control-panel"),
            Self::Throttles => MessageId::new("panel-throttles"),
            Self::Accessories => MessageId::new("panel-accessories"),
            Self::Feedback => MessageId::new("panel-feedback"),
            Self::ProtocolMonitor => MessageId::new("panel-monitor"),
            Self::Parts => MessageId::new("panel-parts"),
            Self::Documents => MessageId::new("panel-documents"),
            Self::RollingStock => MessageId::new("panel-rolling-stock"),
            Self::Decoders => MessageId::new("panel-decoders"),
        }
    }

    /// What belongs into the panel, shown while it is empty.
    pub(crate) const fn description(self) -> MessageId {
        match self {
            Self::TrackPlan => MessageId::new("panel-track-plan-description"),
            Self::Objects => MessageId::new("panel-objects-description"),
            Self::Inspector => MessageId::new("panel-inspector-description"),
            Self::ControlPanel => MessageId::new("panel-control-panel-description"),
            Self::Throttles => MessageId::new("panel-throttles-description"),
            Self::Accessories => MessageId::new("panel-accessories-description"),
            Self::Feedback => MessageId::new("panel-feedback-description"),
            Self::ProtocolMonitor => MessageId::new("panel-monitor-description"),
            Self::Parts => MessageId::new("panel-parts-description"),
            Self::Documents => MessageId::new("panel-documents-description"),
            Self::RollingStock => MessageId::new("panel-rolling-stock-description"),
            Self::Decoders => MessageId::new("panel-decoders-description"),
        }
    }

    /// The panels of `workspace`, its main view first.
    pub(crate) const fn of(workspace: Workspace) -> &'static [Self] {
        match workspace {
            Workspace::Plan => &[Self::TrackPlan, Self::Objects, Self::Inspector],
            Workspace::Simulate | Workspace::Operate => &[
                Self::ControlPanel,
                Self::Throttles,
                Self::Accessories,
                Self::Feedback,
                Self::ProtocolMonitor,
            ],
            Workspace::Build => &[Self::Parts, Self::Documents],
            Workspace::Manage => &[Self::RollingStock, Self::Decoders],
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_panel_is_found_by_its_id() {
        for panel in Panel::ALL {
            assert_eq!(Panel::from_id(panel.id()), Some(panel));
        }
        assert_eq!(Panel::from_id("track"), None);
    }

    #[test]
    fn every_panel_is_in_a_workspace() {
        let used: BTreeSet<_> = Workspace::ALL.into_iter().flat_map(Panel::of).collect();
        assert_eq!(used, Panel::ALL.iter().collect());
    }
}
