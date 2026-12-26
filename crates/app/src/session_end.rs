// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Stopping the layout when the program ends without having asked (R-SAFE-13).

use std::io;
use std::time::Duration;

use spwk_emergency_stop::api::StopInput;
use spwk_platform_native::api::SystemEndWatch;
use spwk_platform_native::api::watch_system_end;
use spwk_shared_kernel::api::Clock;
use spwk_ui::api::LastStop;

use crate::runtime_thread::LayoutState;
use crate::runtime_thread::LayoutWatch;
use crate::stop_path::StopOutcome;
use crate::stop_path::Trigger;

/// How long the end of the program is held up. A command station counts as lost before that, and
/// Windows ends a program that takes five seconds.
const LIMIT: Duration = Duration::from_secs(4);

/// Stops the layout when the windows go for good (ADR-0056 rule 6).
#[derive(Debug)]
pub(crate) struct WindowsEnd<C: Clock> {
    trigger: Trigger<C>,
    layout: LayoutWatch,
}

impl<C: Clock> WindowsEnd<C> {
    pub(crate) const fn new(trigger: Trigger<C>, layout: LayoutWatch) -> Self {
        Self { trigger, layout }
    }
}

impl<C: Clock> LastStop for WindowsEnd<C> {
    fn stop_layout(&self) {
        // Nobody is left to hear how it went.
        let _outcome = stop_layout(&self.trigger, &self.layout, StopInput::Quit);
    }
}

/// Lets `trigger` stop the layout before the operating system ends the program.
pub(crate) fn watch<C: Clock + 'static>(
    trigger: Trigger<C>,
    layout: LayoutWatch,
) -> io::Result<SystemEndWatch> {
    watch_system_end(move || {
        // Nobody is left to hear how it went.
        let _outcome = stop_layout(&trigger, &layout, StopInput::SystemEnd);
    })
}

/// Stops a layout that may run on and waits until that has settled; any other is left alone.
pub(crate) fn stop_layout<C: Clock>(
    trigger: &Trigger<C>,
    layout: &LayoutWatch,
    input: StopInput,
) -> StopOutcome {
    match layout.state() {
        LayoutState::Off => StopOutcome::Settled,
        LayoutState::MayRunOn => trigger.trigger_and_wait(input, LIMIT),
    }
}
