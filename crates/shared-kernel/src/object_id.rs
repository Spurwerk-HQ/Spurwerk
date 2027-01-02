// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! IDs of the objects of a Project and of what the Collection holds.

/// The ID that an object of a Project, or something in the Collection, keeps for good.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(u64);

impl ObjectId {
    /// The first ID of a Project and of the Collection.
    pub const FIRST: Self = Self(1);
    /// The greatest ID, which every JSON reader takes without loss (RFC 7493 §2.2).
    const LAST: u64 = (1 << 53) - 1;

    /// The ID with this number, or `None` if no object can have it.
    #[must_use]
    pub const fn new(number: u64) -> Option<Self> {
        if number >= Self::FIRST.0 && number <= Self::LAST {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The number of the ID.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }

    /// The ID after this one, or `None` after the last.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        Self::new(self.0 + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_end_where_json_would_round_them() {
        assert_eq!(ObjectId::new(0), None);
        let last = ObjectId::new(9_007_199_254_740_991).unwrap();
        assert_eq!(last.next(), None);
        assert_eq!(ObjectId::FIRST.next().unwrap().number(), 2);
    }
}
