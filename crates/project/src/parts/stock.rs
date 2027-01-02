// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much track is bought for the cuts of a layout.

use std::collections::BTreeMap;

use spwk_shared_kernel::api::Length;

const MICROMETRES_PER_MILLIMETRE: f64 = 1000.0;

/// How many pieces of the length `sold` the `cuts` are made of.
///
/// The longest cuts come first, and each is made from the shortest rest that it fits. That is close
/// to the fewest pieces, though not always the fewest.
pub(super) fn stock_count(cuts: impl Iterator<Item = Length>, sold: Length) -> Option<usize> {
    let sold = micrometres(sold);
    if sold == 0 {
        return None;
    }
    let mut cuts: Vec<_> = cuts.map(micrometres).collect();
    cuts.sort_unstable_by(|one, other| other.cmp(one));
    let mut rests: BTreeMap<u64, usize> = BTreeMap::new();
    let mut count = 0;
    for cut in cuts {
        count += usize::try_from(cut / sold).ok()?;
        let cut = cut % sold;
        if cut == 0 {
            continue;
        }
        let rest = rests.range(cut..).next().map(|(rest, _)| *rest);
        let rest = if let Some(rest) = rest {
            take(&mut rests, rest);
            rest
        } else {
            count += 1;
            sold
        };
        *rests.entry(rest - cut).or_default() += 1;
    }
    Some(count)
}

/// Takes one rest of the length `rest` away.
fn take(rests: &mut BTreeMap<u64, usize>, rest: u64) {
    if let Some(number) = rests.get_mut(&rest) {
        *number -= 1;
        if *number == 0 {
            rests.remove(&rest);
        }
    }
}

/// `length` in whole micrometres, which add up without errors.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a cast of a float ends at the limits of the integer"
)]
fn micrometres(length: Length) -> u64 {
    (length.millimetres() * MICROMETRES_PER_MILLIMETRE).round() as u64
}
