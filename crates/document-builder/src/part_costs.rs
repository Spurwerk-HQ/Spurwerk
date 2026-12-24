// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the parts of a layout cost (R-BLD-1).

use spwk_document::api::Argument;
use spwk_document::api::Text;
use spwk_prices::api::Costs;
use spwk_prices::api::Price;
use spwk_prices::api::PriceList;
use spwk_project::api::Part;
use spwk_project::api::PartKind;
use spwk_shared_kernel::api::MessageId;

/// The price of each of several parts and what they cost together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartCosts {
    prices: Vec<Option<Price>>,
    costs: Costs,
}

impl PartCosts {
    /// What `parts` cost with the user's `prices`.
    #[must_use]
    pub fn of(parts: &[Part], prices: &PriceList) -> Self {
        let price = |part: &Part| prices.price_of(part.kind.names());
        let prices: Vec<_> = parts.iter().map(price).collect();
        let lines = parts.iter().map(|part| part.quantity);
        Self {
            costs: Costs::of(lines.zip(prices.iter().copied())),
            prices,
        }
    }

    /// Whether any of the parts has a price.
    #[must_use]
    pub fn has_any(&self) -> bool {
        self.prices.iter().any(Option::is_some)
    }

    /// The price of the part in this place.
    #[must_use]
    pub fn price(&self, place: usize) -> Option<Price> {
        self.prices.get(place).copied().flatten()
    }

    /// The price of one `part` in this place, in words where an article has none.
    #[must_use]
    pub fn unit_price(&self, place: usize, part: &Part) -> Text {
        match self.price(place) {
            Some(price) => Text::Price(price),
            None if part.kind == PartKind::FreeTrack => Text::EMPTY,
            None => MessageId::new("price-none").into(),
        }
    }

    /// The price of as many as are needed; empty where that is not known.
    #[must_use]
    pub fn total_price(&self, place: usize, part: &Part) -> Text {
        let price = self.price(place).zip(part.quantity);
        price.map_or(Text::EMPTY, |(price, quantity)| {
            Text::Price(price.times(quantity))
        })
    }

    /// The sum in each currency and how many lines it leaves out; nothing without any price.
    #[must_use]
    pub fn sums(&self) -> Vec<Text> {
        if !self.has_any() {
            return Vec::new();
        }
        let sums = self.costs.sums().map(|sum| {
            let sum = vec![("price", Argument::Price(sum))];
            Text::Message(MessageId::new("parts-sum"), sum)
        });
        let unknown = self.costs.unknown;
        let gaps = (unknown > 0).then(|| {
            let count = vec![("count", Argument::Count(unknown))];
            Text::Message(MessageId::new("parts-sum-gaps"), count)
        });
        sums.chain(gaps).collect()
    }
}
