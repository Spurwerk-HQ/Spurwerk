// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The tools of the canvas (design system 14 §3).

use eframe::egui::CursorIcon;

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
}

impl Tool {
    /// Every tool.
    pub const ALL: [Self; 3] = [Self::Select, Self::Draw, Self::Cut];

    /// The pointer that shows the tool.
    pub(crate) const fn pointer(self) -> CursorIcon {
        match self {
            Self::Select => CursorIcon::Default,
            Self::Draw => CursorIcon::Crosshair,
            Self::Cut => CursorIcon::Cell,
        }
    }
}
