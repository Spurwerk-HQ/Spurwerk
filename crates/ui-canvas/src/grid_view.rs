// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user has set for the grid of the view (design system 14 §2 and §4).

/// How the view uses the dots of the grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridView {
    /// Whether they are drawn.
    pub dots: GridDots,
    /// Whether they draw to them what joins nothing.
    pub snap: GridSnap,
}

impl GridView {
    /// Shows the dots, or hides them.
    pub const fn toggle_dots(&mut self) {
        self.dots = match self.dots {
            GridDots::Shown => GridDots::Hidden,
            GridDots::Hidden => GridDots::Shown,
        };
    }

    /// Lets the dots draw objects to them, or no longer.
    pub const fn toggle_snap(&mut self) {
        self.snap = match self.snap {
            GridSnap::Off => GridSnap::On,
            GridSnap::On => GridSnap::Off,
        };
    }
}

/// Whether the dots of the grid are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridDots {
    /// They are, as far as they lie apart on the screen.
    #[default]
    Shown,
    /// They are not.
    Hidden,
}

/// Whether objects on the dots of the grid stay there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridSnap {
    /// Objects go anywhere.
    #[default]
    Off,
    /// What joins nothing goes to the nearest dot.
    On,
}
