// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lengths that straights of a track system add up to (R-TRK-22).

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Measures;
use spwk_shared_kernel::api::Length;

/// The steps of a millimetre in which sums are told apart, as fine as makers state lengths.
const STEPS: f64 = 100.0;

/// Straight articles that are laid end to end to fill a length.
#[derive(Clone, Debug)]
pub struct Stock {
    /// One article of each length.
    straights: Vec<(Length, Arc<Article>)>,
    /// What makes the sum of so many steps with the fewest pieces.
    makings: Vec<Option<Making>>,
    /// The steps of every sum in rising order.
    sums: Vec<usize>,
}

/// The last piece of a sum.
#[derive(Clone, Copy, Debug)]
struct Making {
    pieces: u16,
    last: u16,
    length: Length,
}

/// A length that straights of the stock add up to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sum {
    steps: usize,
    pub(crate) length: Length,
}

impl Stock {
    /// The greatest length that is filled at once.
    pub(crate) const LONGEST: Length = Length::from_millimetres(4_000.0);

    /// The stock of the straights among `articles`.
    #[must_use]
    pub fn new(articles: impl IntoIterator<Item = Arc<Article>>) -> Self {
        let mut straights: Vec<(Length, Arc<Article>)> = Vec::new();
        for article in articles {
            let length = article.track.geometry.length();
            let is_straight = matches!(article.track.measures, Measures::Straight { .. });
            let is_new = straights
                .iter()
                .all(|(known, _)| steps(*known) != steps(length));
            if is_straight && is_new && steps(length) > 0 {
                straights.push((length, article));
            }
        }
        // Of two ways with as many pieces, the one with the longest piece stays.
        straights.sort_by(|(one, _), (other, _)| other.total_cmp(one));
        let most = steps(Self::LONGEST);
        let mut makings: Vec<Option<Making>> = vec![None; most + 1];
        if let Some(none) = makings.first_mut() {
            *none = Some(Making {
                pieces: 0,
                last: 0,
                length: Length::ZERO,
            });
        }
        let parts: Vec<_> = (0_u16..)
            .zip(&straights)
            .map(|(index, (length, _))| (index, steps(*length), *length))
            .collect();
        for sum in 1..=most {
            let ways = parts.iter().filter_map(|(last, steps, length)| {
                let before = (*makings.get(sum.checked_sub(*steps)?)?)?;
                Some(Making {
                    pieces: before.pieces.saturating_add(1),
                    last: *last,
                    length: before.length + *length,
                })
            });
            let making = ways.min_by_key(|making| making.pieces);
            if let Some(place) = makings.get_mut(sum) {
                *place = making;
            }
        }
        let sums = makings.iter().enumerate();
        let sums = sums.filter_map(|(steps, making)| making.map(|_| steps));
        Self {
            sums: sums.collect(),
            straights,
            makings,
        }
    }

    /// Whether it holds no straight.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.straights.is_empty()
    }

    /// Every sum, the ones next to `wanted` first.
    pub(crate) fn near(&self, wanted: Length) -> impl Iterator<Item = Sum> {
        let middle = self.sums.partition_point(|sum| *sum <= steps(wanted));
        let (below, above) = self.sums.split_at(middle);
        let known = |steps: &usize| self.sum(*steps);
        let mut below = below.iter().rev().filter_map(known).peekable();
        let mut above = above.iter().filter_map(known).peekable();
        std::iter::from_fn(move || {
            let distance = |sum: Option<&Sum>| {
                sum.map_or(f64::INFINITY, |sum| {
                    (sum.length - wanted).abs().millimetres()
                })
            };
            if distance(below.peek()) <= distance(above.peek()) {
                below.next()
            } else {
                above.next()
            }
        })
    }

    /// The sum next to `wanted`, if it is no further away than `tolerance`.
    pub(crate) fn within(&self, wanted: Length, tolerance: Length) -> Option<Sum> {
        let nearest = self.near(wanted).next()?;
        ((nearest.length - wanted).abs() <= tolerance).then_some(nearest)
    }

    /// The greatest sum that is not longer than `most`.
    pub(crate) fn up_to(&self, most: Length) -> Option<Sum> {
        let count = self.sums.partition_point(|sum| *sum <= steps(most));
        self.sum(*self.sums.get(count.checked_sub(1)?)?)
    }

    fn sum(&self, steps: usize) -> Option<Sum> {
        let making = (*self.makings.get(steps)?)?;
        Some(Sum {
            steps,
            length: making.length,
        })
    }

    /// The straights that make `sum`, the longest first.
    pub(crate) fn straights(&self, sum: Sum) -> Vec<Arc<Article>> {
        let mut made = Vec::new();
        let mut rest = sum.steps;
        while rest > 0
            && let Some(Some(making)) = self.makings.get(rest)
            && let Some((length, article)) = self.straights.get(usize::from(making.last))
        {
            made.push((*length, Arc::clone(article)));
            rest = rest.saturating_sub(steps(*length));
        }
        made.sort_by(|(one, _), (other, _)| other.total_cmp(one));
        made.into_iter().map(|(_, article)| article).collect()
    }
}

/// The nearest whole number of steps; lengths that are not positive have none.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a cast of a float saturates, and the value is a whole number"
)]
fn steps(length: Length) -> usize {
    (length.millimetres() * STEPS).round() as usize
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::test_track::mm;
    use crate::test_track::stock_of;

    fn lengths(stock: &Stock, wanted: f64) -> Vec<f64> {
        let near = stock.near(mm(wanted)).take(3);
        near.map(|sum| sum.length.millimetres()).collect()
    }

    #[test]
    fn a_length_is_made_of_the_fewest_straights() {
        let stock = stock_of(&[230.0, 107.0, 31.0, 230.0]);
        let sum = stock.within(mm(337.3), mm(0.5)).unwrap();
        let made = stock.straights(sum);
        let made: Vec<_> = made.iter().map(|one| one.track.geometry.length()).collect();
        assert_eq!(made, [mm(230.0), mm(107.0)]);
        assert_eq!(stock.within(mm(337.3), mm(0.2)), None);
        assert_eq!(stock.up_to(mm(106.0)).unwrap().length, mm(93.0));
    }

    #[test]
    fn the_next_sums_come_first() {
        let stock = stock_of(&[100.0, 30.0]);
        assert_eq!(lengths(&stock, 101.0), [100.0, 90.0, 120.0]);
        assert_eq!(lengths(&stock, -5.0), [0.0, 30.0, 60.0]);
        assert_eq!(lengths(&Stock::new([]), 50.0), [0.0]);
    }

    proptest! {
        #[test]
        fn a_sum_has_the_length_of_its_straights(wanted in 0.0..4_000.0) {
            let stock = stock_of(&[230.93, 118.98, 107.32, 61.88, 30.77]);
            let sum = stock.near(mm(wanted)).next().unwrap();
            let made = stock.straights(sum);
            let made: f64 = made.iter().map(|one| one.track.geometry.length().millimetres()).sum();
            prop_assert!((made - sum.length.millimetres()).abs() < 1e-6);
        }
    }
}
