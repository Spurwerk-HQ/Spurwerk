// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lengths.

use std::cmp::Ordering;
use std::iter::Sum;
use std::ops::Add;
use std::ops::Div;
use std::ops::Mul;
use std::ops::Neg;
use std::ops::Sub;

const MILLIMETRES_PER_INCH: f64 = 25.4;

/// A length on the layout, held in millimetres.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Length(f64);

impl Length {
    /// No length.
    pub const ZERO: Self = Self(0.0);

    /// A length of `value` millimetres.
    #[must_use]
    pub const fn from_millimetres(value: f64) -> Self {
        Self(value)
    }

    /// A length of `value` inches.
    #[must_use]
    pub const fn from_inches(value: f64) -> Self {
        Self(value * MILLIMETRES_PER_INCH)
    }

    /// The length in millimetres.
    #[must_use]
    pub const fn millimetres(self) -> f64 {
        self.0
    }

    /// The length in inches.
    #[must_use]
    pub const fn inches(self) -> f64 {
        self.0 / MILLIMETRES_PER_INCH
    }

    /// The length without its sign.
    #[must_use]
    pub const fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// Whether the length is neither infinite nor undefined.
    #[must_use]
    pub const fn is_finite(self) -> bool {
        self.0.is_finite()
    }

    /// Orders two lengths, an undefined one last.
    #[must_use]
    pub fn total_cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl Add for Length {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Length {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Neg for Length {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Mul<f64> for Length {
    type Output = Self;

    fn mul(self, factor: f64) -> Self {
        Self(self.0 * factor)
    }
}

impl Div<f64> for Length {
    type Output = Self;

    fn div(self, divisor: f64) -> Self {
        Self(self.0 / divisor)
    }
}

impl Div for Length {
    type Output = f64;

    fn div(self, other: Self) -> f64 {
        self.0 / other.0
    }
}

impl Sum for Length {
    fn sum<I: Iterator<Item = Self>>(lengths: I) -> Self {
        lengths.fold(Self::ZERO, Add::add)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inch_has_25_4_millimetres() {
        assert_eq!(Length::from_inches(2.0), Length::from_millimetres(50.8));
        assert!((Length::from_millimetres(12.7).inches() - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn lengths_add_up() {
        let lengths = [1.5, 2.0, -0.5].map(Length::from_millimetres);
        let sum: Length = lengths.into_iter().sum();
        assert_eq!(sum, Length::from_millimetres(3.0));
    }
}
