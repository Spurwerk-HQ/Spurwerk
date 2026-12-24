// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The units in which people read lengths.

/// How the user reads lengths on the layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LengthUnit {
    /// Millimetres.
    #[default]
    Millimetres,
    /// Centimetres.
    Centimetres,
    /// Inches with decimals.
    Inches,
    /// Inches with fractions of up to 1/64.
    InchFractions,
}
