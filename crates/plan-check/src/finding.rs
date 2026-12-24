// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a check reports.

use glam::DVec2;
use spwk_ports_component::api::ComponentId;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;

/// How bad a finding is, the worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// The layout breaks a limit that the user set or cannot work.
    Error,
    /// The layout may not work as planned.
    Warning,
    /// Something that is often intended.
    Note,
}

/// Something in a Project that the user should know.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// The rule that reports it.
    pub rule: ComponentId,
    /// How bad it is.
    pub severity: Severity,
    /// The sentence that says it.
    pub message: MessageId,
    /// The lengths in that sentence by the names of its variables.
    pub lengths: Vec<(&'static str, Length)>,
    /// The piece that it is about.
    pub piece: ObjectId,
    /// Another piece that it is about.
    pub other: Option<ObjectId>,
    /// Where it is on the layout.
    pub place: DVec2,
}
