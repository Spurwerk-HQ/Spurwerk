// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A number of points that is used up as something is drawn or searched.

use glam::DVec2;

/// How many points what comes next can have.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PointsLeft(usize);

impl PointsLeft {
    pub(crate) const fn of(points: usize) -> Self {
        Self(points)
    }

    /// Whether there are `points` left, which are then taken. Once there are too few, none are left,
    /// so that the rest of a plan does not try in vain.
    pub(crate) const fn take(&mut self, points: usize) -> bool {
        let left = self.0.checked_sub(points);
        self.0 = match left {
            Some(left) => left,
            None => 0,
        };
        left.is_some()
    }

    /// The lines that `lines` makes of at most as many points as it is told, if so many are left;
    /// they are taken then.
    pub(crate) fn take_lines(
        &mut self,
        lines: impl FnOnce(usize) -> Option<Vec<Vec<DVec2>>>,
    ) -> Option<Vec<Vec<DVec2>>> {
        let lines = lines(self.0);
        let count = |lines: &Vec<Vec<DVec2>>| lines.iter().map(Vec::len).sum();
        let count = lines.as_ref().map_or(usize::MAX, count);
        self.take(count).then_some(lines)?
    }

    /// How many points are left.
    pub(crate) const fn count(self) -> usize {
        self.0
    }

    /// Whether nothing is left.
    pub(crate) const fn is_used_up(self) -> bool {
        self.0 == 0
    }

    /// Gives back what a piece took that is no longer drawn.
    pub(crate) const fn give_back(&mut self, points: usize) {
        self.0 = self.0.saturating_add(points);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_taken_comes_back() {
        let mut left = PointsLeft(10);
        assert!(left.take(8));
        assert!(!left.take(3));
        assert!(left.is_used_up());
        left.give_back(8);
        assert!(left.take(8));
    }
}
