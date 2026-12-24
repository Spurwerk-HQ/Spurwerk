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
    /// What the checks of the plan found.
    Findings,
    /// The layers of the plan.
    Layers,
    /// The values of the selection.
    Inspector,
    /// The articles that can be placed.
    Catalogue,
    /// The diagram that turnouts, routes and signals are operated on.
    ControlPanel,
    /// The throttles.
    Throttles,
    /// The parts that a layout needs.
    Parts,
    /// The parts of a list from a file.
    PartsFile,
    /// The documents for building a layout.
    Documents,
    /// The vehicles.
    RollingStock,
    /// The decoders and their settings.
    Decoders,
}

impl Panel {
    const ALL: [Self; 13] = [
        Self::TrackPlan,
        Self::Objects,
        Self::Findings,
        Self::Layers,
        Self::Inspector,
        Self::Catalogue,
        Self::ControlPanel,
        Self::Throttles,
        Self::Parts,
        Self::PartsFile,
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
            Self::Findings => "findings",
            Self::Layers => "layers",
            Self::Inspector => "inspector",
            Self::Catalogue => "catalogue",
            Self::ControlPanel => "control-panel",
            Self::Throttles => "throttles",
            Self::Parts => "parts",
            Self::PartsFile => "parts-file",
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
            Self::Findings => MessageId::new("panel-findings"),
            Self::Layers => MessageId::new("panel-layers"),
            Self::Inspector => MessageId::new("panel-inspector"),
            Self::Catalogue => MessageId::new("panel-catalogue"),
            Self::ControlPanel => MessageId::new("panel-control-panel"),
            Self::Throttles => MessageId::new("panel-throttles"),
            Self::Parts => MessageId::new("panel-parts"),
            Self::PartsFile => MessageId::new("panel-parts-file"),
            Self::Documents => MessageId::new("panel-documents"),
            Self::RollingStock => MessageId::new("panel-rolling-stock"),
            Self::Decoders => MessageId::new("panel-decoders"),
        }
    }

    /// The panel whose place this one shares unless the user moves it.
    pub(crate) const fn companion(self) -> Option<Self> {
        match self {
            Self::Findings | Self::Layers => Some(Self::Objects),
            Self::Catalogue => Some(Self::Inspector),
            Self::Documents => Some(Self::PartsFile),
            Self::TrackPlan
            | Self::Objects
            | Self::Inspector
            | Self::ControlPanel
            | Self::Throttles
            | Self::Parts
            | Self::PartsFile
            | Self::RollingStock
            | Self::Decoders => None,
        }
    }

    /// The panels of `workspace`, its main view first.
    pub(crate) const fn of(workspace: Workspace) -> &'static [Self] {
        match workspace {
            Workspace::Plan => &[
                Self::TrackPlan,
                Self::Objects,
                Self::Findings,
                Self::Layers,
                Self::Inspector,
                Self::Catalogue,
            ],
            Workspace::Simulate | Workspace::Operate => &[Self::ControlPanel, Self::Throttles],
            Workspace::Build => &[Self::Parts, Self::PartsFile, Self::Documents],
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
