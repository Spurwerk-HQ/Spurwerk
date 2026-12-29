// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The values of the examples.

use spwk_ports_platform::api::ControlSize;
use spwk_ports_platform::api::Marked;

/// The values that the examples of a component share, whatever their state.
#[derive(Clone, Debug)]
pub(crate) struct Samples {
    pub(crate) marked: Marked,
    /// The place of the choice among two.
    pub(crate) choice: usize,
    pub(crate) size: ControlSize,
    /// From 0 to 1.
    pub(crate) share: f64,
    /// What the user typed into a field; until then the fields hold a sample.
    pub(crate) text: Option<String>,
    pub(crate) number: Option<f64>,
    /// The selected row of a table.
    pub(crate) row: usize,
}

impl Default for Samples {
    fn default() -> Self {
        Self {
            marked: Marked::Yes,
            choice: 0,
            size: ControlSize::Automatic,
            share: 0.5,
            text: None,
            number: Some(1.0),
            row: 1,
        }
    }
}
