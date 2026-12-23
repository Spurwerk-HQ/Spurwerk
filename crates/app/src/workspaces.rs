// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The workspaces that this build holds.

use spwk_ui::api::Workspace;

/// The workspace of every build with a window.
pub(crate) const FIRST: Workspace = Workspace::Plan;

/// The workspaces of the enabled features after the first, in the order of the workbench.
pub(crate) fn others() -> Vec<Workspace> {
    Workspace::ALL
        .into_iter()
        .filter(|workspace| is_enabled(*workspace))
        .collect()
}

fn is_enabled(workspace: Workspace) -> bool {
    match workspace {
        Workspace::Plan => false,
        Workspace::Simulate => cfg!(feature = "workspace-simulate"),
        Workspace::Build => cfg!(feature = "workspace-build"),
        Workspace::Manage => cfg!(feature = "workspace-manage"),
        Workspace::Operate => cfg!(feature = "workspace-operate"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_full_program_holds_every_workspace() {
        let workspaces: Vec<_> = [FIRST].into_iter().chain(others()).collect();
        if cfg!(feature = "full") {
            assert_eq!(workspaces, Workspace::ALL);
        }
        assert!(workspaces.starts_with(&[Workspace::Plan]));
    }
}
