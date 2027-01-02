// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A list that does not grow without end.

/// The first items of a list whose length someone else decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundedList<T> {
    items: Vec<T>,
    most: usize,
    is_cut: bool,
}

impl<T> BoundedList<T> {
    /// An empty list that keeps at most `most` items.
    #[must_use]
    pub const fn new(most: usize) -> Self {
        Self {
            items: Vec::new(),
            most,
            is_cut: false,
        }
    }

    /// Adds `item`, or drops it if the list is full.
    pub fn push(&mut self, item: T) {
        if self.items.len() < self.most {
            self.items.push(item);
        } else {
            self.is_cut = true;
        }
    }

    /// The items kept.
    #[must_use]
    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// Whether items were dropped.
    #[must_use]
    pub const fn is_cut(&self) -> bool {
        self.is_cut
    }

    /// Puts the items kept in the order of what `key` gives for them.
    pub fn sort_by_key<K: Ord>(&mut self, key: impl FnMut(&T) -> K) {
        self.items.sort_by_key(key);
    }

    /// The items kept, without the list.
    #[must_use]
    pub fn into_items(self) -> Vec<T> {
        self.items
    }
}

/// Reads no item behind the first that does not fit.
impl<T> Extend<T> for BoundedList<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, items: I) {
        for item in items {
            self.push(item);
            if self.is_cut {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_first_items_and_says_when_there_were_more() {
        let mut list = BoundedList::new(2);
        list.extend([2, 1]);
        assert!(!list.is_cut());
        list.extend(0..);
        assert!(list.is_cut());
        assert_eq!(list.items(), [2, 1]);
        list.sort_by_key(|item| *item);
        assert_eq!(list.into_items(), [1, 2]);
    }
}
