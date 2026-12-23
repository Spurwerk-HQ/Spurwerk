// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The activity workspaces of the workbench.

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_shared_kernel::api::MessageId;

/// One of the activities the workbench is divided into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Workspace {
    /// Track plan, heights, wiring and scenery.
    Plan,
    /// Test runs on the virtual layout.
    Simulate,
    /// Lists, documents and commissioning.
    Build,
    /// Rolling stock, decoders and maintenance.
    Manage,
    /// Control panel, throttles and automation.
    Operate,
}

impl Workspace {
    /// Every workspace, in the order in which the workbench shows them.
    pub const ALL: [Self; 5] = [
        Self::Plan,
        Self::Simulate,
        Self::Build,
        Self::Manage,
        Self::Operate,
    ];

    /// What this workspace says about itself in the component list.
    #[must_use]
    pub const fn descriptor(self) -> ComponentDescriptor {
        let (id, name, description) = match self {
            Self::Plan => (
                "workspace.plan",
                "workspace-plan",
                "workspace-plan-description",
            ),
            Self::Simulate => (
                "workspace.simulate",
                "workspace-simulate",
                "workspace-simulate-description",
            ),
            Self::Build => (
                "workspace.build",
                "workspace-build",
                "workspace-build-description",
            ),
            Self::Manage => (
                "workspace.manage",
                "workspace-manage",
                "workspace-manage-description",
            ),
            Self::Operate => (
                "workspace.operate",
                "workspace-operate",
                "workspace-operate-description",
            ),
        };
        ComponentDescriptor {
            id: ComponentId::new(id),
            name: MessageId::new(name),
            description: MessageId::new(description),
            extension_point: ExtensionPoint::UiContribution,
            origin: Origin::BuiltIn,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn describes_each_workspace_without_constructing_it() {
        let descriptors = Workspace::ALL.map(Workspace::descriptor);
        let ids: BTreeSet<_> = descriptors.iter().map(|descriptor| descriptor.id).collect();
        let names: BTreeSet<_> = descriptors
            .iter()
            .map(|descriptor| descriptor.name)
            .collect();
        assert_eq!(ids.len(), Workspace::ALL.len());
        assert_eq!(names.len(), Workspace::ALL.len());
    }
}
