// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which distances between rails make sense.

use spwk_shared_kernel::api::Length;

/// The least gauge, well below that of the smallest models.
pub const LEAST_GAUGE: Length = Length::from_millimetres(1.0);
/// The greatest gauge, above those of full-size railways.
pub const GREATEST_GAUGE: Length = Length::from_millimetres(2_000.0);

/// Whether track can have this gauge.
#[must_use]
pub fn is_gauge(gauge: Length) -> bool {
    (LEAST_GAUGE..=GREATEST_GAUGE).contains(&gauge)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_and_full_size_railways_have_a_gauge() {
        for gauge in [1.0, 3.0, 6.5, 16.5, 45.0, 184.15, 1435.0, 1676.0, 2000.0] {
            assert!(is_gauge(Length::from_millimetres(gauge)), "{gauge}");
        }
        for gauge in [-16.5, 0.0, 1e-9, 0.99, 2000.1, f64::INFINITY, f64::NAN] {
            assert!(!is_gauge(Length::from_millimetres(gauge)), "{gauge}");
        }
    }
}
