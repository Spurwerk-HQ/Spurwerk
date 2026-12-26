// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Scales.

/// How many times smaller than its prototype a model is, 87 for H0.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Scale(f64);

impl Scale {
    /// As large as the prototype.
    pub const FULL_SIZE: Self = Self(1.0);

    /// The scale 1 : `ratio`, or `None` if the ratio is not a number above zero.
    #[must_use]
    pub fn new(ratio: f64) -> Option<Self> {
        (ratio.is_finite() && ratio > 0.0).then_some(Self(ratio))
    }

    /// The number behind the colon of 1 : 87.
    #[must_use]
    pub const fn ratio(self) -> f64 {
        self.0
    }
}
