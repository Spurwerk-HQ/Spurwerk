// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the windows show that they are alive (ADR-0011 rule 7).

use std::fmt::Debug;

use eframe::egui::Context;

/// Watches over the thread of the windows. No call waits.
pub trait Supervision: Debug {
    /// Takes a sign of life. The layout stops when the next one takes too long.
    fn beat(&self);

    /// Wakes `windows` from time to time while they have to give signs of life.
    fn keep_awake(&self, windows: WindowWaker);
}

/// Lets the windows run once more, from any thread.
#[derive(Clone)]
pub struct WindowWaker(Context);

impl Debug for WindowWaker {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(std::any::type_name::<Self>())
    }
}

impl WindowWaker {
    pub(crate) const fn new(context: Context) -> Self {
        Self(context)
    }

    /// Makes the windows give a sign of life soon, also while the user moves one of them.
    ///
    /// Waits for the windows when they are drawing.
    pub fn wake(&self) {
        self.0.request_repaint();
    }
}
