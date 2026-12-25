// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The orderly end of the operation (ADR-0011 rule 11).

use std::sync::mpsc::Receiver;

use spwk_emergency_stop::api::StopInput;
use spwk_shared_kernel::api::Clock;
use spwk_ui::api::StopTrigger as _;

use crate::runtime_thread::LayoutState;
use crate::runtime_thread::LayoutWatch;
use crate::stop_path::PathEnd;
use crate::stop_path::Trigger;

/// Stops a layout that may run on when it is dropped, and waits for the end of the runtime.
///
/// The emergency stop ends after that, once every command station has confirmed the stop or counts
/// as lost.
#[derive(Debug)]
pub(crate) struct OperationEnd<C: Clock> {
    layout: LayoutWatch,
    runtime: Receiver<LayoutState>,
    trigger: Trigger<C>,
    _path: PathEnd,
}

impl<C: Clock> OperationEnd<C> {
    pub(super) const fn new(
        layout: LayoutWatch,
        runtime: Receiver<LayoutState>,
        trigger: Trigger<C>,
        path: PathEnd,
    ) -> Self {
        Self {
            layout,
            runtime,
            trigger,
            _path: path,
        }
    }
}

impl<C: Clock> Drop for OperationEnd<C> {
    fn drop(&mut self) {
        // The runtime may be slow or hang, so the stop does not wait for it.
        let layout = self.layout.state();
        if layout == LayoutState::MayRunOn {
            self.trigger.trigger(StopInput::Quit);
        }
        // A runtime that ended without a word has crashed, and nobody knows what the layout does.
        let layout_at_end = self.runtime.recv().unwrap_or(LayoutState::MayRunOn);
        if layout == LayoutState::Off && layout_at_end == LayoutState::MayRunOn {
            self.trigger.trigger(StopInput::Quit);
        }
    }
}
