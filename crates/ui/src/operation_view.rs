// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the panels for operation show.

use spwk_runtime::api::Snapshot;

/// The operation as the panels see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OperationView<'a> {
    pub(crate) snapshot: &'a Snapshot,
    /// Whether an emergency stop is not released yet.
    pub(crate) is_stopped: bool,
}
