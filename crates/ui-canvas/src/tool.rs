// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The tools of the canvas (design system 14 §3).

use eframe::egui::CursorIcon;

use crate::figure::Figure;
use crate::measurement::Instrument;

/// What the primary button of the mouse does on the plan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tool {
    /// Selects and moves objects.
    #[default]
    Select,
    /// Draws track of no article.
    Draw,
    /// Cuts track in two.
    Cut,
    /// Adds a drawing object of this kind.
    Annotate(Figure),
    /// Measures on the plan and changes nothing.
    Measure(Instrument),
}

impl Tool {
    /// The tools for track.
    pub const TRACK: [Self; 3] = [Self::Select, Self::Draw, Self::Cut];

    /// The pointer that shows the tool.
    pub(crate) const fn pointer(self) -> CursorIcon {
        match self {
            Self::Select => CursorIcon::Default,
            Self::Annotate(Figure::Text) => CursorIcon::Text,
            Self::Draw | Self::Annotate(_) | Self::Measure(_) => CursorIcon::Crosshair,
            Self::Cut => CursorIcon::Cell,
        }
    }
}
