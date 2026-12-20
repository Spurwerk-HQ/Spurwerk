// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scripted tour: one focus change or announcement per step, at a fixed pace, so that a
//! screen reader's output can be compared with what each step exposes.

use std::time::{Duration, Instant};

/// What a tour step does.
#[derive(Clone, Copy, Debug)]
pub enum Action {
    /// Focuses the widget registered under this key.
    Focus(&'static str),
    /// Focuses the plan object with this index.
    FocusObject(usize),
    /// Sets the inspector's article to the one with this index, leaving the focus where it is.
    ChooseArticle(usize),
    /// Opens the article drop-down list's popup, leaving the focus where it is.
    OpenArticleList,
    /// Closes the article drop-down list's popup without a new choice.
    CloseArticleList,
    /// Toggles the selection of the current plan object, as Space does.
    ToggleSelection,
    EmergencyStop,
    ReleaseStop,
    OpenDialog,
    CloseDialog,
}

/// One step: the action and what the step exposes to a screen reader.
pub struct Step {
    pub action: Action,
    pub expect: &'static str,
}

/// The steps of the tour.
pub const STEPS: &[Step] = &[
    Step {
        action: Action::Focus("tool.select"),
        expect: "Toolbar button \"Select\", selected",
    },
    Step {
        action: Action::Focus("tool.estop"),
        expect: "Button \"Emergency stop\"",
    },
    Step {
        action: Action::Focus("table.row1"),
        expect: "Table row \"Turnout W3, 24611 left\"",
    },
    Step {
        action: Action::Focus("layers.station"),
        expect: "Check box \"Station\", checked",
    },
    Step {
        action: Action::Focus("insp.name"),
        expect: "Text field \"Name\", value \"Turnout W3, 24611 left\"",
    },
    Step {
        action: Action::Focus("insp.radius"),
        expect: "Number field \"Radius\", value 360 mm",
    },
    Step {
        action: Action::Focus("insp.locked"),
        expect: "Check box \"Locked\", not checked",
    },
    Step {
        action: Action::Focus("insp.article"),
        expect: "Combo box \"Article\", value \"24611 left\"",
    },
    Step {
        action: Action::ChooseArticle(1),
        expect: "Combo box \"Article\" keeps the focus, value \"24612 right\"",
    },
    Step {
        action: Action::OpenArticleList,
        expect: "List of articles open below the combo box, which keeps the focus",
    },
    Step {
        action: Action::CloseArticleList,
        expect: "List closed, combo box \"Article\", value \"24612 right\"",
    },
    Step {
        action: Action::Focus("insp.speed"),
        expect: "Slider \"Speed limit\", value 40 km/h",
    },
    Step {
        action: Action::FocusObject(0),
        expect: "Canvas object \"Straight G1, 24188\"",
    },
    Step {
        action: Action::FocusObject(1),
        expect: "Canvas object \"Turnout W3, 24611 left\"",
    },
    Step {
        action: Action::FocusObject(3),
        expect: "Canvas symbol \"Free end of W3, 15°\"",
    },
    Step {
        action: Action::FocusObject(4),
        expect: "Canvas symbol \"Error: polarity conflict at W3\"",
    },
    Step {
        action: Action::FocusObject(1),
        expect: "Canvas object \"Turnout W3, 24611 left\"",
    },
    Step {
        action: Action::ToggleSelection,
        expect: "Selected state on W3; polite: \"Turnout W3, 24611 left selected. 1 object selected.\"",
    },
    Step {
        action: Action::EmergencyStop,
        expect: "Assertive: \"Emergency stop: all trains stopped.\"",
    },
    Step {
        action: Action::ReleaseStop,
        expect: "Polite: \"Emergency stop released.\"",
    },
    Step {
        action: Action::OpenDialog,
        expect: "Dialog \"Delete object?\", focus on button \"Cancel\"",
    },
    Step {
        action: Action::CloseDialog,
        expect: "Dialog closed, focus back on the canvas",
    },
];

/// A running tour.
pub struct Tour {
    index: usize,
    next_at: Instant,
    pace: Duration,
}

impl Tour {
    /// Starts a tour at step `from` (counted from 1); its first step comes after one pace.
    pub fn new(pace: Duration, from: usize) -> Self {
        Self {
            index: from.saturating_sub(1),
            next_at: Instant::now() + pace,
            pace,
        }
    }

    /// The step that is due now, with its 1-based number; advances the tour.
    pub fn due(&mut self) -> Option<(usize, &'static Step)> {
        if Instant::now() < self.next_at {
            return None;
        }
        let step = STEPS.get(self.index)?;
        self.index += 1;
        self.next_at = Instant::now() + self.pace;
        Some((self.index, step))
    }

    /// Whether every step has run.
    pub fn finished(&self) -> bool {
        self.index >= STEPS.len()
    }

    /// Time until the next step.
    pub fn wait(&self) -> Duration {
        self.next_at.saturating_duration_since(Instant::now())
    }
}
