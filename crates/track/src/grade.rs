// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Grades.

use spwk_shared_kernel::api::Length;

/// The rise of a track in relation to its length in plan. It is negative where the track falls.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Grade {
    percent: f64,
}

impl Grade {
    /// The grade of track that rises by `rise` over `length`, measured along the centre line in
    /// plan; `None` without a length.
    #[must_use]
    pub fn of(rise: Length, length: Length) -> Option<Self> {
        let percent = 100.0 * rise.millimetres() / length.millimetres();
        percent.is_finite().then_some(Self { percent })
    }

    /// The millimetres of rise on 100 millimetres.
    #[must_use]
    pub const fn percent(self) -> f64 {
        self.percent
    }

    /// The grade in the other direction.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self {
            percent: -self.percent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    #[test]
    fn a_grade_is_the_rise_in_relation_to_the_length() {
        let grade = Grade::of(mm(25.0), mm(1000.0)).unwrap();
        assert!((grade.percent() - 2.5).abs() < 1e-12);
        assert!((grade.reversed().percent() + 2.5).abs() < 1e-12);
    }

    #[test]
    fn track_without_a_length_has_no_grade() {
        assert_eq!(Grade::of(mm(25.0), mm(0.0)), None);
        assert_eq!(Grade::of(mm(0.0), mm(0.0)), None);
    }
}
