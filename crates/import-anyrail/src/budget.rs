// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A limit for work that many objects of a plan share.

/// What is left of an amount of work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Budget(usize);

/// More work than the budget allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Spent;

impl Budget {
    pub(crate) const fn new(most: usize) -> Self {
        Self(most)
    }

    /// Takes `work` from what is left. Nothing is left once it was not enough.
    pub(crate) fn spend(&mut self, work: usize) -> Result<(), Spent> {
        let left = self.0.checked_sub(work);
        self.0 = left.unwrap_or(0);
        left.map(|_| ()).ok_or(Spent)
    }

    /// Does work with at most `most` of what is left, and takes what that spends.
    pub(crate) fn within<T>(&mut self, most: usize, work: impl FnOnce(&mut Self) -> T) -> T {
        let share = self.0.min(most);
        let mut part = Self(share);
        let done = work(&mut part);
        self.0 -= share - part.0;
        done
    }
}

/// What the track of a plan may still take, since many parts may name the same lines, ends and
/// steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TrackBudget {
    /// How often places and curves are compared.
    pub(crate) comparisons: Budget,
    /// For how many cubic curves a simpler one is looked for.
    pub(crate) conversions: Budget,
}

impl TrackBudget {
    const MOST_COMPARISONS: usize = 5_000_000;
    /// A conversion takes up to a millisecond.
    const MOST_CONVERSIONS: usize = 10_000;

    pub(crate) const fn new() -> Self {
        Self {
            comparisons: Budget::new(Self::MOST_COMPARISONS),
            conversions: Budget::new(Self::MOST_CONVERSIONS),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_ends_with_its_last_piece() {
        let mut budget = Budget::new(3);
        assert_eq!(budget.spend(2), Ok(()));
        assert_eq!(budget.spend(1), Ok(()));
        assert_eq!(budget.spend(0), Ok(()));
        assert_eq!(budget.spend(1), Err(Spent));

        let mut budget = Budget::new(3);
        assert_eq!(budget.spend(4), Err(Spent));
        assert_eq!(budget.spend(1), Err(Spent));
    }

    #[test]
    fn a_part_of_a_budget_spends_the_whole() {
        let mut budget = Budget::new(5);
        assert_eq!(budget.within(3, |part| part.spend(4)), Err(Spent));
        assert_eq!(budget, Budget::new(2));
        assert_eq!(budget.within(3, |part| part.spend(2)), Ok(()));
        assert_eq!(budget, Budget::new(0));
    }
}
