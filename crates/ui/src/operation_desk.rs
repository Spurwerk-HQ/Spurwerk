// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The operation of the layout as the windows see it, and what they ask of it (04 §5.2).

use std::fmt::Debug;

use spwk_runtime::api::Request;
use spwk_runtime::api::Snapshot;

/// The operation runtime outside the window's thread. No call waits.
pub trait OperationDesk: Debug {
    /// The newest state that the runtime told.
    fn snapshot(&mut self) -> &Snapshot;

    /// Whether trains may go on without the program, also because of something that the runtime has
    /// not dealt with yet, so that the snapshot does not show it.
    fn may_run_on(&self) -> bool;

    /// Asks for something to be done after everything asked before.
    ///
    /// # Errors
    ///
    /// Returns [`OperationBusy`] when the runtime does not take it in.
    fn ask(&mut self, request: Request) -> Result<(), OperationBusy>;
}

/// The runtime has more to do than it can take in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationBusy;
