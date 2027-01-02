// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Layers.

use spwk_shared_kernel::api::ObjectId;

/// A colour that the user picked, as red, green and blue in sRGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour(pub [u8; 3]);

/// A sheet of the plan that is shown, hidden and locked as one (R-TRK-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    /// The ID of the layer.
    pub id: ObjectId,
    /// The name that the user gave, or an empty one for the first layer of a new plan.
    pub name: String,
    /// Whether the plan shows the layer.
    pub is_visible: bool,
    /// Whether the layer keeps its pieces from being changed.
    pub is_locked: bool,
    /// Whether the layer is a module of its own.
    pub is_module: bool,
    /// The colour of its track, or `None` for the colour of the theme.
    pub colour: Option<Colour>,
}

impl Layer {
    /// A visible, unlocked layer.
    #[must_use]
    pub const fn new(id: ObjectId, name: String) -> Self {
        Self {
            id,
            name,
            is_visible: true,
            is_locked: false,
            is_module: false,
            colour: None,
        }
    }
}
