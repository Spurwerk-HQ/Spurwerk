// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port of a check.

use std::fmt::Debug;

use spwk_ports_component::api::ComponentDescriptor;
use spwk_project::api::Project;

use crate::finding::Finding;

/// A check of a Project (07 §3.1).
///
/// The same Project gives the same findings in the same order.
pub trait CheckRule: Debug + Send {
    /// What the check says about itself.
    fn descriptor(&self) -> ComponentDescriptor;

    /// Adds what it finds in `project` to `findings`.
    fn check(&self, project: &Project, findings: &mut Vec<Finding>);
}
