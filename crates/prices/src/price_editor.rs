// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Changes of the price list, which the user can take back.

use std::sync::Arc;

use spwk_shared_kernel::api::ArticleKey;

use crate::price::PriceEntry;
use crate::price_list::PriceList;
use crate::price_list::TooManyPrices;

/// How many changes can be taken back.
const MOST_CHANGES: usize = 100;

/// A change of the price list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PriceCommand {
    /// The brands and numbers whose prices go first.
    pub remove: Vec<ArticleKey>,
    /// The prices that are kept then, in place of those for the same articles.
    pub keep: Vec<PriceEntry>,
}

/// What can be taken back and done again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PriceHistory {
    /// Whether the last change can be taken back.
    pub undo: bool,
    /// Whether a change that was taken back can be done again.
    pub redo: bool,
}

/// The price list with its earlier states.
#[derive(Clone, Debug, Default)]
pub struct PriceEditor {
    prices: Arc<PriceList>,
    before: Vec<Arc<PriceList>>,
    after: Vec<Arc<PriceList>>,
}

impl PriceEditor {
    /// An editor for `prices` without earlier states.
    #[must_use]
    pub fn new(prices: PriceList) -> Self {
        Self {
            prices: Arc::new(prices),
            ..Self::default()
        }
    }

    /// The list as it is.
    #[must_use]
    pub const fn prices(&self) -> &Arc<PriceList> {
        &self.prices
    }

    /// What can be taken back and done again.
    #[must_use]
    pub const fn history(&self) -> PriceHistory {
        PriceHistory {
            undo: !self.before.is_empty(),
            redo: !self.after.is_empty(),
        }
    }

    /// Changes the list; a change without effect is not kept in the history.
    ///
    /// # Errors
    ///
    /// Returns an error, and changes nothing, if the list would hold too many prices.
    pub fn execute(&mut self, command: PriceCommand) -> Result<(), TooManyPrices> {
        let prices = PriceList::clone(&self.prices);
        let prices = command.remove.iter().fold(prices, PriceList::without);
        let prices = prices.with(command.keep)?;
        if prices != *self.prices {
            self.before.push(Arc::clone(&self.prices));
            if self.before.len() > MOST_CHANGES {
                self.before.remove(0);
            }
            self.after.clear();
            self.prices = Arc::new(prices);
        }
        Ok(())
    }

    /// Takes the last change back.
    pub fn undo(&mut self) {
        if let Some(before) = self.before.pop() {
            let now = std::mem::replace(&mut self.prices, before);
            self.after.push(now);
        }
    }

    /// Does the change again that was taken back last.
    pub fn redo(&mut self) {
        if let Some(after) = self.after.pop() {
            let now = std::mem::replace(&mut self.prices, after);
            self.before.push(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amount::Amount;
    use crate::price::Price;

    fn keep(number: &str, amount: &str) -> PriceCommand {
        let price = Price {
            amount: Amount::from_decimal(amount).unwrap(),
            currency: "EUR".parse().unwrap(),
        };
        PriceCommand {
            keep: vec![PriceEntry::new("Example", number, price).unwrap()],
            ..PriceCommand::default()
        }
    }

    #[test]
    fn every_change_can_be_taken_back_and_done_again() {
        let mut editor = PriceEditor::default();
        editor.undo();
        let mut states = vec![Arc::clone(editor.prices())];
        let gone = PriceCommand {
            remove: vec![ArticleKey::new("Example", "G1")],
            ..PriceCommand::default()
        };
        for command in [keep("G1", "3"), keep("G1", "4"), gone] {
            editor.execute(command).unwrap();
            states.push(Arc::clone(editor.prices()));
        }
        for state in states.iter().rev().skip(1) {
            editor.undo();
            assert_eq!(editor.prices(), state);
        }
        assert_eq!(
            (editor.history().undo, editor.history().redo),
            (false, true)
        );
        for state in states.iter().skip(1) {
            editor.redo();
            assert_eq!(editor.prices(), state);
        }
        assert_eq!(
            (editor.history().undo, editor.history().redo),
            (true, false)
        );
    }

    #[test]
    fn a_change_without_effect_leaves_no_trace() {
        let mut editor = PriceEditor::default();
        editor.execute(PriceCommand::default()).unwrap();
        assert_eq!(editor.history(), PriceHistory::default());
    }
}
