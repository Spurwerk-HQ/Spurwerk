// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The orderly end of the operation (ADR-0011 rule 11).

use std::sync::mpsc::Receiver;

use spwk_emergency_stop::api::StopInput;
use spwk_shared_kernel::api::Clock;
use spwk_ui::api::StopTrigger as _;

use crate::runtime_thread::LayoutAtEnd;
use crate::stop_path::PathEnd;
use crate::stop_path::Trigger;

/// Waits for the end of the runtime when it is dropped, and stops a layout that may run on.
///
/// The emergency stop ends after that, once every command station has confirmed the stop or counts
/// as lost.
#[derive(Debug)]
pub(crate) struct OperationEnd<C: Clock> {
    runtime: Receiver<LayoutAtEnd>,
    trigger: Trigger<C>,
    _path: PathEnd,
}

impl<C: Clock> OperationEnd<C> {
    pub(super) const fn new(
        runtime: Receiver<LayoutAtEnd>,
        trigger: Trigger<C>,
        path: PathEnd,
    ) -> Self {
        Self {
            runtime,
            trigger,
            _path: path,
        }
    }
}

impl<C: Clock> Drop for OperationEnd<C> {
    fn drop(&mut self) {
        // A runtime that ended without a word has crashed, and nobody knows what the layout does.
        let layout = self.runtime.recv().unwrap_or(LayoutAtEnd::MayRunOn);
        if layout == LayoutAtEnd::MayRunOn {
            self.trigger.trigger(StopInput::Quit);
        }
    }
}
