// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Shift+Escape probe of design system 16 §5: each scenario sets up a focus situation, logs a
//! ready line naming the keys an outside script sends, and logs what the stop shortcut and egui
//! did once the keys have arrived.

use std::time::{Duration, Instant};

/// Situation a scenario sets up before the keys arrive.
#[derive(Clone, Copy, Debug)]
pub enum Setup {
    /// Focuses the widget registered under this key.
    Focus(&'static str),
    /// Focuses the plan object with this index.
    FocusObject(usize),
    /// Opens the menu of the menu-bar entry registered under this key.
    OpenMenu(&'static str),
    OpenDialog,
}

/// One scenario: its setup and the keys to send, in the syntax of .NET `SendKeys`.
pub struct Scenario {
    pub name: &'static str,
    pub setup: Setup,
    pub keys: &'static str,
}

/// The scenarios, in order; the last two send a plain Escape as a control.
pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "text field",
        setup: Setup::Focus("insp.name"),
        keys: "+{ESC}",
    },
    Scenario {
        name: "canvas object",
        setup: Setup::FocusObject(1),
        keys: "+{ESC}",
    },
    Scenario {
        name: "open menu",
        setup: Setup::OpenMenu("menu.file"),
        keys: "+{ESC}",
    },
    Scenario {
        name: "modal dialog",
        setup: Setup::OpenDialog,
        keys: "+{ESC}",
    },
    Scenario {
        name: "open menu, plain Escape",
        setup: Setup::OpenMenu("menu.file"),
        keys: "{ESC}",
    },
    Scenario {
        name: "modal dialog, plain Escape",
        setup: Setup::OpenDialog,
        keys: "{ESC}",
    },
];

/// Time from the setup to the ready line, so that a screen reader has read the new focus.
const SETTLE: Duration = Duration::from_millis(1500);
/// Time from the ready line to the result, for the keys and the announcement they cause.
const LISTEN: Duration = Duration::from_millis(4000);
/// Time from the result to the next setup, for the release announcement.
const RESET: Duration = Duration::from_millis(2500);

/// What the probe asks the app to do in this frame.
pub enum Due {
    Setup(&'static Scenario),
    Ready(usize, &'static Scenario),
    Result(usize, &'static Scenario),
    Reset,
    Finished,
}

#[derive(Clone, Copy)]
enum Phase {
    Setup,
    Ready,
    Result,
    Reset,
}

/// A running probe.
pub struct Probe {
    index: usize,
    phase: Phase,
    next_at: Instant,
}

impl Probe {
    /// Starts the probe; its first setup comes after `delay`.
    pub fn new(delay: Duration) -> Self {
        Self {
            index: 0,
            phase: Phase::Setup,
            next_at: Instant::now() + delay,
        }
    }

    /// The step due now, if any; advances the probe.
    pub fn due(&mut self) -> Option<Due> {
        if Instant::now() < self.next_at {
            return None;
        }
        let Some(scenario) = SCENARIOS.get(self.index) else {
            return Some(Due::Finished);
        };
        let n = self.index + 1;
        let (due, next, wait) = match self.phase {
            Phase::Setup => (Due::Setup(scenario), Phase::Ready, SETTLE),
            Phase::Ready => (Due::Ready(n, scenario), Phase::Result, LISTEN),
            Phase::Result => (Due::Result(n, scenario), Phase::Reset, Duration::ZERO),
            Phase::Reset => {
                self.index += 1;
                (Due::Reset, Phase::Setup, RESET)
            }
        };
        self.phase = next;
        self.next_at = Instant::now() + wait;
        Some(due)
    }

    /// Time until the next step.
    pub fn wait(&self) -> Duration {
        self.next_at.saturating_duration_since(Instant::now())
    }
}
